export interface Link {
  title: string;
  url: string;
}

export interface Course {
  id: number;
  name: string;
  code: string;
  syllabus_body: string | null;
  html_url: string | null;
}

export type TaskSource = "canvas" | "syllabus" | "catchup";
export type TaskKind = "assignment" | "quiz" | "exam" | "reading" | "catchup" | "other";
export type TaskStatus = "open" | "done" | "dropped";

export interface Task {
  id: string;
  course_id: number | null;
  source: TaskSource;
  kind: TaskKind;
  title: string;
  description: string | null;
  due_at: string | null; // ISO instant
  points: number | null;
  html_url: string | null;
  est_minutes: number | null;
  est_source: "llm" | "default" | "user" | null;
  status: TaskStatus;
  links: Link[];
  note: string | null;
}

export interface Material {
  id: string;
  course_id: number;
  title: string;
  html_url: string;
  download_url: string | null;
  kind: "file" | "module_item";
}

export interface MeetingPattern {
  course_id: number;
  days: number[]; // 0 = Sunday ... 6 = Saturday
  start_time: string; // "HH:MM" 24h
  end_time: string;
  term_start: string; // "YYYY-MM-DD"
  term_end: string;
  no_class_dates: string[];
}

export type MeetingStatus = "unmarked" | "attended" | "missed";

export interface Meeting {
  id: string;
  course_id: number;
  date: string; // local "YYYY-MM-DD"
  start_at: string; // ISO instant
  end_at: string;
  lecture_number: number;
  status: MeetingStatus;
}

export type BlockStatus = "planned" | "done" | "skipped";

export interface Block {
  id: string;
  task_id: string;
  start_at: string;
  end_at: string;
  status: BlockStatus;
  notified: number; // 1 once a scheduled ntfy push exists for it
}

export interface DayWindow {
  start: string; // "HH:MM"
  end: string;
}

export interface Availability {
  /** Study window per weekday (0 = Sunday). null = no studying that day. */
  windows: Record<number, DayWindow | null>;
  maxBlockMinutes: number;
  minBlockMinutes: number;
  breakMinutes: number;
  bufferHours: number;
  horizonDays: number;
}

export const DEFAULT_AVAILABILITY: Availability = {
  windows: {
    0: { start: "13:00", end: "21:00" },
    1: { start: "09:00", end: "22:00" },
    2: { start: "09:00", end: "22:00" },
    3: { start: "09:00", end: "22:00" },
    4: { start: "09:00", end: "22:00" },
    5: { start: "09:00", end: "17:00" },
    6: null,
  },
  maxBlockMinutes: 50,
  minBlockMinutes: 25,
  breakMinutes: 10,
  bufferHours: 12,
  horizonDays: 14,
};
