import { z } from "zod";
import type { Db } from "../db/db";
import { listBlocks, listCourses, listMeetings, listTasks } from "../db/repo";
import { extractJson, llmChat, type ChatMessage, type LlmConfig } from "../llm/provider";
import type { FetchLike } from "../platform/http";
import { addDays, fmtDateTime, toLocalDateStr, WEEKDAYS } from "../lib/time";
import { attendanceSummary } from "../attendance/meetings";

/**
 * Chat = LLM + three tool actions. The model answers with JSON:
 *   {"reply": "...", "action": null | {"type": "mark_missed", "course_id": 1, "date": "YYYY-MM-DD"}
 *                                   | {"type": "list_due", "days": 7} | {"type": "replan"}}
 * Actions run the exact same code as the buttons. Non-JSON replies are shown as plain text.
 */
const ActionSchema = z.discriminatedUnion("type", [
  z.object({ type: z.literal("mark_missed"), course_id: z.coerce.number(), date: z.string() }),
  z.object({ type: z.literal("list_due"), days: z.coerce.number().default(7) }),
  z.object({ type: z.literal("replan") }),
]);
export type ChatAction = z.infer<typeof ActionSchema>;

const ResponseSchema = z.object({
  reply: z.string().default(""),
  action: ActionSchema.nullable().optional().catch(null),
});

export interface ParsedReply {
  reply: string;
  action: ChatAction | null;
}

export function parseChatReply(text: string): ParsedReply {
  try {
    const r = ResponseSchema.parse(extractJson(text));
    return { reply: r.reply, action: r.action ?? null };
  } catch {
    return { reply: text.trim(), action: null };
  }
}

export async function buildContext(db: Db, now = new Date()): Promise<string> {
  const courses = await listCourses(db);
  const soon = addDays(now, 14).toISOString();
  const tasks = await listTasks(db, `status = 'open' AND due_at > $1 AND due_at < $2`, [now.toISOString(), soon]);
  const blocks = await listBlocks(db, `status = 'planned' AND start_at > $1 AND start_at < $2`, [now.toISOString(), addDays(now, 7).toISOString()]);
  const code = new Map(courses.map((c) => [c.id, c.code]));
  const taskTitle = new Map(tasks.map((t) => [t.id, t.title]));
  const lines: string[] = [];
  lines.push(`Today: ${toLocalDateStr(now)} (${WEEKDAYS[now.getDay()]}), time ${now.toTimeString().slice(0, 5)}.`);
  lines.push(`\nCOURSES (course_id | code | name | attendance):`);
  const recentFrom = addDays(now, -14);
  const recent: string[] = [];
  for (const c of courses) {
    const ms = await listMeetings(db, c.id);
    const s = attendanceSummary(ms, now);
    lines.push(`${c.id} | ${c.code} | ${c.name} | ${ms.length ? `attended ${s.attended}/${s.held}, missed ${s.missed}` : "no class schedule yet"}`);
    for (const m of ms) {
      const d = new Date(m.start_at);
      if (d >= recentFrom && d <= now) recent.push(`${c.code} lecture ${m.lecture_number} on ${m.date} (${WEEKDAYS[d.getDay()]})${m.status === "missed" ? " [MISSED]" : ""}`);
    }
  }
  lines.push(`\nRECENT CLASSES (last 14 days):\n${recent.join("\n") || "none"}`);
  lines.push(`\nDUE IN NEXT 14 DAYS:\n${tasks.map((t) => `- ${t.course_id != null ? code.get(t.course_id) : ""} ${t.title} — due ${fmtDateTime(t.due_at!)}`).join("\n") || "nothing"}`);
  lines.push(`\nSTUDY BLOCKS NEXT 7 DAYS:\n${blocks.map((b) => `- ${fmtDateTime(b.start_at)}: ${taskTitle.get(b.task_id) ?? b.task_id}`).join("\n") || "none"}`);
  return lines.join("\n");
}

export const SYSTEM_PROMPT = `You are a concise study assistant for a college student. You can see their courses, classes, deadlines and study plan below.
Reply with ONLY a JSON object: {"reply": "<short answer for the student>", "action": <action or null>}
Actions you can take:
- {"type":"mark_missed","course_id":<id from COURSES>,"date":"YYYY-MM-DD"}  when the student says they missed/skipped a class. Resolve words like "yesterday" or "Monday" to a date using Today.
- {"type":"list_due","days":<n>}  when they ask what's due.
- {"type":"replan"}  when they ask to rebuild/refresh their schedule.
Use null when no action is needed. Never invent deadlines that are not listed.`;

export async function askAssistant(
  cfg: LlmConfig,
  context: string,
  history: ChatMessage[],
  userText: string,
  fetchImpl?: FetchLike,
): Promise<ParsedReply> {
  const messages: ChatMessage[] = [
    { role: "system", content: `${SYSTEM_PROMPT}\n\n${context}` },
    ...history.slice(-10),
    { role: "user", content: userText },
  ];
  const text = await llmChat(cfg, messages, { json: true, temperature: 0.3 }, fetchImpl);
  return parseChatReply(text);
}

/** Pick the class meeting a "missed" action refers to: exact date, else latest meeting within 7 days before it. */
export async function resolveMeeting(db: Db, courseId: number, date: string) {
  const ms = await listMeetings(db, courseId);
  const exact = ms.find((m) => m.date === date);
  if (exact) return exact;
  const before = ms.filter((m) => m.date <= date).pop();
  if (before && (new Date(date).getTime() - new Date(before.date).getTime()) / 86400_000 <= 7) return before;
  return null;
}
