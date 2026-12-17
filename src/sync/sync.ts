import type { Db } from "../db/db";
import { setSetting, upsertCanvasTask, upsertCourse, upsertMaterial } from "../db/repo";
import type { CanvasAssignment, CanvasClient } from "../canvas/client";
import type { Task, TaskKind } from "../lib/types";
import { htmlToText } from "../lib/text";

export interface SyncResult {
  courses: number;
  assignments: number;
  materials: number;
  warnings: string[];
}

const DONE_STATES = new Set(["submitted", "graded", "pending_review", "complete"]);

export function assignmentKind(a: CanvasAssignment): TaskKind {
  if (a.is_quiz_assignment || a.submission_types?.includes("online_quiz")) return "quiz";
  if (/\b(exam|midterm|final)\b/i.test(a.name)) return "exam";
  return "assignment";
}

export function assignmentToTask(a: CanvasAssignment, courseId: number): Task {
  const submitted = DONE_STATES.has(a.submission?.workflow_state ?? "");
  return {
    id: `canvas-${a.id}`,
    course_id: courseId,
    source: "canvas",
    kind: assignmentKind(a),
    title: a.name,
    description: htmlToText(a.description).slice(0, 1500) || null,
    due_at: a.due_at,
    points: a.points_possible,
    html_url: a.html_url,
    est_minutes: null,
    est_source: null,
    status: submitted ? "done" : "open",
    links: [{ title: "Open in Canvas", url: a.html_url }],
    note: null,
  };
}

/** Pull courses, assignments, files and module items from Canvas into the local DB. */
export async function syncCanvas(db: Db, client: CanvasClient, onProgress?: (msg: string) => void): Promise<SyncResult> {
  const result: SyncResult = { courses: 0, assignments: 0, materials: 0, warnings: [] };
  onProgress?.("Fetching courses…");
  const courses = await client.courses();
  for (const c of courses) {
    if (!c.name) continue; // access-restricted courses come back without a name
    await upsertCourse(db, {
      id: c.id,
      name: c.name,
      code: c.course_code || c.name,
      syllabus_body: c.syllabus_body ?? null,
      html_url: client.courseHtmlUrl(c.id),
    });
    result.courses++;
    const label = c.course_code || c.name;

    onProgress?.(`${label}: assignments…`);
    try {
      for (const a of await client.assignments(c.id)) {
        await upsertCanvasTask(db, assignmentToTask(a, c.id));
        result.assignments++;
      }
    } catch (e) {
      result.warnings.push(`${label}: assignments unavailable (${(e as Error).message.slice(0, 80)})`);
    }

    onProgress?.(`${label}: files…`);
    try {
      for (const f of await client.files(c.id)) {
        await upsertMaterial(db, {
          id: `file-${f.id}`,
          course_id: c.id,
          title: f.display_name,
          html_url: client.fileHtmlUrl(c.id, f.id),
          download_url: f.url,
          kind: "file",
        });
        result.materials++;
      }
    } catch {
      // Many courses hide the Files tab from students; module items usually still work.
    }

    onProgress?.(`${label}: modules…`);
    try {
      for (const m of await client.modules(c.id)) {
        for (const it of m.items ?? []) {
          if (!["File", "Page", "ExternalUrl"].includes(it.type)) continue;
          const url = it.html_url ?? it.external_url;
          if (!url) continue;
          await upsertMaterial(db, {
            id: `mod-${it.id}`,
            course_id: c.id,
            title: it.title,
            html_url: url,
            download_url: null,
            kind: "module_item",
          });
          result.materials++;
        }
      }
    } catch (e) {
      result.warnings.push(`${label}: modules unavailable (${(e as Error).message.slice(0, 80)})`);
    }
  }
  await setSetting(db, "last_sync", new Date().toISOString());
  return result;
}
