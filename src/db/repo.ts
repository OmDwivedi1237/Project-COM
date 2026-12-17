import type { Db } from "./db";
import type { Block, Course, Link, Material, Meeting, MeetingPattern, Task } from "../lib/types";

// ---------- settings ----------
export async function getSetting(db: Db, key: string): Promise<string | null> {
  const rows = await db.select<{ value: string }>(`SELECT value FROM settings WHERE key = $1`, [key]);
  return rows[0]?.value ?? null;
}
export async function setSetting(db: Db, key: string, value: string): Promise<void> {
  await db.execute(
    `INSERT INTO settings (key, value) VALUES ($1, $2) ON CONFLICT(key) DO UPDATE SET value = excluded.value`,
    [key, value],
  );
}
export async function getJsonSetting<T>(db: Db, key: string, fallback: T): Promise<T> {
  const v = await getSetting(db, key);
  if (!v) return fallback;
  try {
    return JSON.parse(v) as T;
  } catch {
    return fallback;
  }
}

// ---------- courses ----------
export async function upsertCourse(db: Db, c: Course): Promise<void> {
  await db.execute(
    `INSERT INTO courses (id, name, code, syllabus_body, html_url) VALUES ($1, $2, $3, $4, $5)
     ON CONFLICT(id) DO UPDATE SET name = excluded.name, code = excluded.code,
       syllabus_body = excluded.syllabus_body, html_url = excluded.html_url`,
    [c.id, c.name, c.code, c.syllabus_body, c.html_url],
  );
}
export const listCourses = (db: Db) => db.select<Course>(`SELECT * FROM courses ORDER BY code`);
export async function getCourse(db: Db, id: number): Promise<Course | null> {
  return (await db.select<Course>(`SELECT * FROM courses WHERE id = $1`, [id]))[0] ?? null;
}

// ---------- tasks ----------
type TaskRow = Omit<Task, "links"> & { links: string };
const toTask = (r: TaskRow): Task => ({ ...r, links: safeLinks(r.links) });
function safeLinks(s: string): Link[] {
  try {
    const v = JSON.parse(s);
    return Array.isArray(v) ? v : [];
  } catch {
    return [];
  }
}

/** Full upsert (used for syllabus + catch-up tasks we own entirely). */
export async function upsertTask(db: Db, t: Task): Promise<void> {
  await db.execute(
    `INSERT INTO tasks (id, course_id, source, kind, title, description, due_at, points, html_url,
       est_minutes, est_source, status, links, note)
     VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14)
     ON CONFLICT(id) DO UPDATE SET course_id = excluded.course_id, source = excluded.source, kind = excluded.kind,
       title = excluded.title, description = excluded.description, due_at = excluded.due_at, points = excluded.points,
       html_url = excluded.html_url, est_minutes = excluded.est_minutes, est_source = excluded.est_source,
       status = excluded.status, links = excluded.links, note = excluded.note`,
    [t.id, t.course_id, t.source, t.kind, t.title, t.description, t.due_at, t.points, t.html_url,
     t.est_minutes, t.est_source, t.status, JSON.stringify(t.links), t.note],
  );
}

/**
 * Canvas sync upsert: refreshes Canvas-owned fields but keeps the user's estimate,
 * and never re-opens a task the user dropped.
 */
export async function upsertCanvasTask(db: Db, t: Task): Promise<void> {
  await db.execute(
    `INSERT INTO tasks (id, course_id, source, kind, title, description, due_at, points, html_url,
       est_minutes, est_source, status, links, note)
     VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,NULL,NULL,$10,$11,NULL)
     ON CONFLICT(id) DO UPDATE SET title = excluded.title, description = excluded.description,
       due_at = excluded.due_at, points = excluded.points, html_url = excluded.html_url, kind = excluded.kind,
       status = CASE WHEN tasks.status = 'dropped' THEN 'dropped'
                     WHEN excluded.status = 'done' THEN 'done' ELSE tasks.status END`,
    [t.id, t.course_id, t.source, t.kind, t.title, t.description, t.due_at, t.points, t.html_url,
     t.status, JSON.stringify(t.links)],
  );
}

export async function listTasks(db: Db, where = "1=1", params: unknown[] = []): Promise<Task[]> {
  const rows = await db.select<TaskRow>(`SELECT * FROM tasks WHERE ${where} ORDER BY due_at IS NULL, due_at`, params);
  return rows.map(toTask);
}
export async function getTask(db: Db, id: string): Promise<Task | null> {
  const r = (await db.select<TaskRow>(`SELECT * FROM tasks WHERE id = $1`, [id]))[0];
  return r ? toTask(r) : null;
}
export async function setTaskStatus(db: Db, id: string, status: Task["status"]): Promise<void> {
  await db.execute(`UPDATE tasks SET status = $1 WHERE id = $2`, [status, id]);
}
export async function setTaskEstimate(db: Db, id: string, minutes: number, source: Task["est_source"]): Promise<void> {
  await db.execute(`UPDATE tasks SET est_minutes = $1, est_source = $2 WHERE id = $3`, [minutes, source, id]);
}

// ---------- materials ----------
export async function upsertMaterial(db: Db, m: Material): Promise<void> {
  await db.execute(
    `INSERT INTO materials (id, course_id, title, html_url, download_url, kind) VALUES ($1,$2,$3,$4,$5,$6)
     ON CONFLICT(id) DO UPDATE SET title = excluded.title, html_url = excluded.html_url,
       download_url = excluded.download_url`,
    [m.id, m.course_id, m.title, m.html_url, m.download_url, m.kind],
  );
}
export const listMaterials = (db: Db, courseId: number) =>
  db.select<Material>(`SELECT * FROM materials WHERE course_id = $1 ORDER BY kind, title`, [courseId]);

// ---------- meeting patterns + meetings ----------
type PatternRow = Omit<MeetingPattern, "days" | "no_class_dates"> & { days: string; no_class_dates: string };
export async function savePattern(db: Db, p: MeetingPattern): Promise<void> {
  await db.execute(
    `INSERT INTO meeting_patterns (course_id, days, start_time, end_time, term_start, term_end, no_class_dates)
     VALUES ($1,$2,$3,$4,$5,$6,$7)
     ON CONFLICT(course_id) DO UPDATE SET days = excluded.days, start_time = excluded.start_time,
       end_time = excluded.end_time, term_start = excluded.term_start, term_end = excluded.term_end,
       no_class_dates = excluded.no_class_dates`,
    [p.course_id, JSON.stringify(p.days), p.start_time, p.end_time, p.term_start, p.term_end,
     JSON.stringify(p.no_class_dates)],
  );
}
export async function getPattern(db: Db, courseId: number): Promise<MeetingPattern | null> {
  const r = (await db.select<PatternRow>(`SELECT * FROM meeting_patterns WHERE course_id = $1`, [courseId]))[0];
  return r ? { ...r, days: JSON.parse(r.days), no_class_dates: JSON.parse(r.no_class_dates) } : null;
}

/** Replace a course's meetings, keeping attendance marks for meetings that still exist. */
export async function replaceMeetings(db: Db, courseId: number, meetings: Omit<Meeting, "status">[]): Promise<void> {
  const old = await listMeetings(db, courseId);
  const status = new Map(old.map((m) => [m.id, m.status]));
  await db.execute(`DELETE FROM meetings WHERE course_id = $1`, [courseId]);
  for (const m of meetings) {
    await db.execute(
      `INSERT INTO meetings (id, course_id, date, start_at, end_at, lecture_number, status) VALUES ($1,$2,$3,$4,$5,$6,$7)`,
      [m.id, m.course_id, m.date, m.start_at, m.end_at, m.lecture_number, status.get(m.id) ?? "unmarked"],
    );
  }
}
export const listMeetings = (db: Db, courseId: number) =>
  db.select<Meeting>(`SELECT * FROM meetings WHERE course_id = $1 ORDER BY start_at`, [courseId]);
export const listMeetingsBetween = (db: Db, fromIso: string, toIso: string) =>
  db.select<Meeting>(`SELECT * FROM meetings WHERE end_at > $1 AND start_at < $2 ORDER BY start_at`, [fromIso, toIso]);
export async function getMeeting(db: Db, id: string): Promise<Meeting | null> {
  return (await db.select<Meeting>(`SELECT * FROM meetings WHERE id = $1`, [id]))[0] ?? null;
}
export async function setMeetingStatus(db: Db, id: string, status: Meeting["status"]): Promise<void> {
  await db.execute(`UPDATE meetings SET status = $1 WHERE id = $2`, [status, id]);
}

// ---------- blocks ----------
export const listBlocks = (db: Db, where = "1=1", params: unknown[] = []) =>
  db.select<Block>(`SELECT * FROM blocks WHERE ${where} ORDER BY start_at`, params);
export async function insertBlock(db: Db, b: Block): Promise<void> {
  await db.execute(
    `INSERT OR REPLACE INTO blocks (id, task_id, start_at, end_at, status, notified) VALUES ($1,$2,$3,$4,$5,$6)`,
    [b.id, b.task_id, b.start_at, b.end_at, b.status, b.notified],
  );
}
export async function deleteBlock(db: Db, id: string): Promise<void> {
  await db.execute(`DELETE FROM blocks WHERE id = $1`, [id]);
}
export async function setBlockStatus(db: Db, id: string, status: Block["status"]): Promise<void> {
  await db.execute(`UPDATE blocks SET status = $1 WHERE id = $2`, [status, id]);
}
export async function setBlockNotified(db: Db, id: string, notified: number): Promise<void> {
  await db.execute(`UPDATE blocks SET notified = $1 WHERE id = $2`, [notified, id]);
}

// ---------- chat ----------
export interface ChatRow {
  id: number;
  role: "user" | "assistant";
  content: string;
  created_at: string;
}
export const listChat = (db: Db, limit = 50) =>
  db.select<ChatRow>(`SELECT * FROM (SELECT * FROM chat ORDER BY id DESC LIMIT $1) ORDER BY id`, [limit]);
export async function addChat(db: Db, role: ChatRow["role"], content: string): Promise<void> {
  await db.execute(`INSERT INTO chat (role, content, created_at) VALUES ($1,$2,$3)`, [role, content, new Date().toISOString()]);
}
export async function clearChat(db: Db): Promise<void> {
  await db.execute(`DELETE FROM chat`);
}
