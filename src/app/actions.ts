import type { Db } from "../db/db";
import {
  getCourse, listCourses, listMaterials, listTasks, replaceMeetings, savePattern, setTaskEstimate, upsertTask,
} from "../db/repo";
import { CanvasClient } from "../canvas/client";
import { syncCanvas, type SyncResult } from "../sync/sync";
import { canvasReady, llmReady, ntfyReady, type AppConfig } from "../lib/config";
import type { LlmConfig } from "../llm/provider";
import { replan, type ReplanResult } from "../planner/replan";
import { syncNotifications, type NotifySyncResult } from "../notify/ntfy";
import { defaultEstimate, estimateWithLlm } from "../planner/estimate";
import { htmlToText } from "../lib/text";
import { pdfToText } from "../syllabus/pdf";
import { generateMeetings } from "../attendance/meetings";
import { markMissed, unmarkMissed, type MissedResult } from "../attendance/missed";
import type { MeetingPattern, Task, TaskKind } from "../lib/types";
import type { SyllabusItem } from "../syllabus/extract";
import { atLocalTime, slugify, toLocalDateStr } from "../lib/time";

export function canvasClient(cfg: AppConfig): CanvasClient {
  if (!canvasReady(cfg)) throw new Error("Add your Canvas URL and token in Setup first.");
  return new CanvasClient(cfg.canvasBaseUrl!, cfg.canvasToken!);
}

export function llmConfig(cfg: AppConfig): LlmConfig {
  if (!llmReady(cfg)) throw new Error("Configure an AI model in Setup first.");
  return { baseUrl: cfg.llmBaseUrl!, model: cfg.llmModel!, apiKey: cfg.llmApiKey };
}

export interface ChangeResult {
  replan: ReplanResult;
  notify: NotifySyncResult | null;
}

/** Run after anything that changes tasks/meetings: re-plan, then update phone pings. */
export async function afterChange(db: Db, cfg: AppConfig, now = new Date(), opts: { full?: boolean } = {}): Promise<ChangeResult> {
  const r = await replan(db, cfg.availability, now, opts);
  let notify: NotifySyncResult | null = null;
  if (ntfyReady(cfg)) notify = await syncNotifications(db, { server: cfg.ntfyServer, topic: cfg.ntfyTopic! }, r.removed, now);
  return { replan: r, notify };
}

/** Fill in effort estimates for open tasks that have none: LLM guess if configured, else defaults. */
export async function estimateMissing(db: Db, cfg: AppConfig): Promise<{ llm: number; fallback: number; error?: string }> {
  const tasks = await listTasks(db, `status = 'open' AND est_minutes IS NULL AND due_at > $1`, [new Date().toISOString()]);
  let llm = 0, fallback = 0;
  let error: string | undefined;
  let guesses = new Map<string, number>();
  if (tasks.length && llmReady(cfg)) {
    const courses = new Map((await listCourses(db)).map((c) => [c.id, c.code]));
    try {
      guesses = await estimateWithLlm(llmConfig(cfg), tasks, (id) => (id != null ? courses.get(id) ?? "" : ""));
    } catch (e) {
      error = (e as Error).message;
    }
  }
  for (const t of tasks) {
    const g = guesses.get(t.id);
    if (g) {
      await setTaskEstimate(db, t.id, g, "llm");
      llm++;
    } else {
      await setTaskEstimate(db, t.id, defaultEstimate(t), "default");
      fallback++;
    }
  }
  return { llm, fallback, error };
}

export interface FullSyncResult {
  sync: SyncResult;
  estimates: Awaited<ReturnType<typeof estimateMissing>>;
  change: ChangeResult;
}

export async function runSync(db: Db, cfg: AppConfig, onProgress?: (m: string) => void): Promise<FullSyncResult> {
  const sync = await syncCanvas(db, canvasClient(cfg), onProgress);
  onProgress?.("Estimating effort…");
  const estimates = await estimateMissing(db, cfg);
  onProgress?.("Planning…");
  const change = await afterChange(db, cfg);
  return { sync, estimates, change };
}

/** Syllabus text for a course: Canvas syllabus page first, else a PDF named like "syllabus". */
export async function syllabusTextFromCanvas(db: Db, cfg: AppConfig, courseId: number): Promise<{ text: string; source: string }> {
  const course = await getCourse(db, courseId);
  const body = htmlToText(course?.syllabus_body);
  if (body.length >= 300) return { text: body, source: "Canvas syllabus page" };
  const file = (await listMaterials(db, courseId)).find((m) => /syllabus/i.test(m.title) && m.download_url && /\.pdf$/i.test(m.title));
  if (file?.download_url) {
    const bytes = await canvasClient(cfg).download(file.download_url);
    return { text: await pdfToText(bytes), source: file.title };
  }
  if (body) return { text: body, source: "Canvas syllabus page (short)" };
  throw new Error("No syllabus found on Canvas for this course. Upload the PDF instead.");
}

function itemToTask(courseId: number, item: SyllabusItem): Task {
  const kindMap: Record<SyllabusItem["type"], TaskKind> = {
    exam: "exam", quiz: "quiz", assignment: "assignment", reading: "reading", other: "other",
  };
  const titleMap: Record<SyllabusItem["type"], string> = {
    exam: `Study for ${item.title}`, quiz: `Prep: ${item.title}`, reading: `Read: ${item.title}`,
    assignment: item.title, other: item.title,
  };
  // Prep/reading must be done before class that day; assignments are due end of day.
  const dueTime = item.type === "assignment" || item.type === "other" ? "23:59" : "08:00";
  return {
    id: `syl-${courseId}-${item.date}-${slugify(item.title)}`,
    course_id: courseId,
    source: "syllabus",
    kind: kindMap[item.type],
    title: titleMap[item.type],
    description: `From syllabus: ${item.title} (${item.date})`,
    due_at: atLocalTime(item.date, dueTime).toISOString(),
    points: null,
    html_url: null,
    est_minutes: null,
    est_source: null,
    status: "open",
    links: [],
    note: null,
  };
}

/** Indexes of syllabus items that probably duplicate a Canvas assignment (same course, same day). */
export function likelyDuplicates(items: SyllabusItem[], canvasTasks: Task[]): Set<number> {
  const days = new Set(canvasTasks.filter((t) => t.due_at).map((t) => toLocalDateStr(new Date(t.due_at!))));
  const out = new Set<number>();
  items.forEach((it, i) => {
    if ((it.type === "assignment" || it.type === "quiz") && days.has(it.date)) out.add(i);
  });
  return out;
}

/** Save the user-reviewed syllabus: meeting pattern -> numbered lectures, items -> tasks. */
export async function saveSyllabusReview(
  db: Db,
  cfg: AppConfig,
  pattern: MeetingPattern | null,
  courseId: number,
  items: SyllabusItem[],
): Promise<{ meetings: number; tasks: number; change: ChangeResult }> {
  let meetings = 0;
  if (pattern) {
    await savePattern(db, pattern);
    const generated = generateMeetings(pattern);
    await replaceMeetings(db, courseId, generated);
    meetings = generated.length;
  }
  for (const it of items) await upsertTask(db, itemToTask(courseId, it));
  await estimateMissing(db, cfg);
  return { meetings, tasks: items.length, change: await afterChange(db, cfg) };
}

export async function missedAndPlan(db: Db, cfg: AppConfig, meetingId: string): Promise<MissedResult & { change: ChangeResult }> {
  const r = await markMissed(db, meetingId);
  return { ...r, change: await afterChange(db, cfg) };
}

export async function unmissAndPlan(db: Db, cfg: AppConfig, meetingId: string): Promise<ChangeResult> {
  await unmarkMissed(db, meetingId);
  return afterChange(db, cfg);
}
