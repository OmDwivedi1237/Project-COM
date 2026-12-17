import type { Db } from "./db";

const STATEMENTS = [
  `CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT)`,
  `CREATE TABLE IF NOT EXISTS courses (
     id INTEGER PRIMARY KEY, name TEXT NOT NULL, code TEXT NOT NULL,
     syllabus_body TEXT, html_url TEXT)`,
  `CREATE TABLE IF NOT EXISTS tasks (
     id TEXT PRIMARY KEY, course_id INTEGER, source TEXT NOT NULL, kind TEXT NOT NULL,
     title TEXT NOT NULL, description TEXT, due_at TEXT, points REAL, html_url TEXT,
     est_minutes INTEGER, est_source TEXT, status TEXT NOT NULL DEFAULT 'open',
     links TEXT NOT NULL DEFAULT '[]', note TEXT)`,
  `CREATE TABLE IF NOT EXISTS materials (
     id TEXT PRIMARY KEY, course_id INTEGER NOT NULL, title TEXT NOT NULL,
     html_url TEXT NOT NULL, download_url TEXT, kind TEXT NOT NULL)`,
  `CREATE TABLE IF NOT EXISTS meeting_patterns (
     course_id INTEGER PRIMARY KEY, days TEXT NOT NULL, start_time TEXT NOT NULL, end_time TEXT NOT NULL,
     term_start TEXT NOT NULL, term_end TEXT NOT NULL, no_class_dates TEXT NOT NULL DEFAULT '[]')`,
  `CREATE TABLE IF NOT EXISTS meetings (
     id TEXT PRIMARY KEY, course_id INTEGER NOT NULL, date TEXT NOT NULL,
     start_at TEXT NOT NULL, end_at TEXT NOT NULL, lecture_number INTEGER NOT NULL,
     status TEXT NOT NULL DEFAULT 'unmarked')`,
  `CREATE TABLE IF NOT EXISTS blocks (
     id TEXT PRIMARY KEY, task_id TEXT NOT NULL, start_at TEXT NOT NULL, end_at TEXT NOT NULL,
     status TEXT NOT NULL DEFAULT 'planned', notified INTEGER NOT NULL DEFAULT 0)`,
  `CREATE TABLE IF NOT EXISTS chat (
     id INTEGER PRIMARY KEY AUTOINCREMENT, role TEXT NOT NULL, content TEXT NOT NULL, created_at TEXT NOT NULL)`,
  `CREATE INDEX IF NOT EXISTS idx_meetings_course ON meetings(course_id, start_at)`,
  `CREATE INDEX IF NOT EXISTS idx_blocks_start ON blocks(start_at)`,
];

export async function migrate(db: Db): Promise<void> {
  for (const s of STATEMENTS) await db.execute(s);
}
