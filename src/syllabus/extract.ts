import { z } from "zod";
import { llmJson, type LlmConfig } from "../llm/provider";
import type { FetchLike } from "../platform/http";
import { toLocalDateStr, WEEKDAYS } from "../lib/time";
import { normalizeDate, normalizeDays, normalizeTime } from "./normalize";

export const ITEM_TYPES = ["exam", "quiz", "assignment", "reading", "other"] as const;
export type SyllabusItemType = (typeof ITEM_TYPES)[number];

const RawSchema = z.object({
  meeting: z
    .object({
      days: z.array(z.union([z.string(), z.number()])).default([]),
      start_time: z.string().nullable().optional(),
      end_time: z.string().nullable().optional(),
    })
    .nullable()
    .optional(),
  term_start: z.string().nullable().optional(),
  term_end: z.string().nullable().optional(),
  no_class_dates: z.array(z.string()).nullable().optional(),
  items: z
    .array(
      z.object({
        date: z.string().nullable().optional(),
        type: z.string().nullable().optional(),
        title: z.string().nullable().optional(),
      }),
    )
    .nullable()
    .optional(),
});

export interface SyllabusItem {
  date: string;
  type: SyllabusItemType;
  title: string;
}

/** Cleaned extraction, ready for the review screen. Every field may need the user's correction. */
export interface SyllabusExtraction {
  days: number[];
  start_time: string | null;
  end_time: string | null;
  term_start: string | null;
  term_end: string | null;
  no_class_dates: string[];
  items: SyllabusItem[];
}

const MAX_CHARS = 14000;

export function buildSyllabusPrompt(courseLabel: string, text: string, today = new Date()) {
  const system = `You extract structured data from a college course syllabus. Reply with ONLY a JSON object, no prose.`;
  const user = `Today is ${toLocalDateStr(today)} (${WEEKDAYS[today.getDay()]}). Course: ${courseLabel}.

Return JSON with exactly this shape:
{
  "meeting": {"days": ["Mon","Wed","Fri"], "start_time": "10:00", "end_time": "10:50"},
  "term_start": "YYYY-MM-DD",
  "term_end": "YYYY-MM-DD",
  "no_class_dates": ["YYYY-MM-DD"],
  "items": [{"date": "YYYY-MM-DD", "type": "exam|quiz|assignment|reading|other", "title": "Midterm 1"}]
}
Rules:
- "meeting" is the LECTURE schedule (not labs/office hours). Times are 24h HH:MM.
- Dates must be YYYY-MM-DD. If the syllabus omits the year, use the year of the current term.
- no_class_dates: holidays, breaks, cancelled classes (one entry per date; expand ranges).
- items: exams, quizzes, major due dates and readings that have specific dates. Max 60 items.
- Use null for anything not stated. Do not invent dates.

SYLLABUS:
${text.slice(0, MAX_CHARS)}`;
  return [
    { role: "system" as const, content: system },
    { role: "user" as const, content: user },
  ];
}

export function cleanExtraction(raw: z.infer<typeof RawSchema>): SyllabusExtraction {
  const items: SyllabusItem[] = [];
  for (const it of raw.items ?? []) {
    const date = normalizeDate(it.date);
    const title = (it.title ?? "").trim();
    if (!date || !title) continue;
    const t = (it.type ?? "other").toLowerCase();
    items.push({ date, title: title.slice(0, 120), type: (ITEM_TYPES as readonly string[]).includes(t) ? (t as SyllabusItemType) : "other" });
  }
  items.sort((a, b) => a.date.localeCompare(b.date));
  return {
    days: normalizeDays(raw.meeting?.days ?? []),
    start_time: normalizeTime(raw.meeting?.start_time),
    end_time: normalizeTime(raw.meeting?.end_time),
    term_start: normalizeDate(raw.term_start),
    term_end: normalizeDate(raw.term_end),
    no_class_dates: (raw.no_class_dates ?? []).map(normalizeDate).filter((d): d is string => Boolean(d)),
    items,
  };
}

export async function extractSyllabus(
  cfg: LlmConfig,
  courseLabel: string,
  text: string,
  fetchImpl?: FetchLike,
): Promise<SyllabusExtraction> {
  if (text.trim().length < 50) throw new Error("Syllabus text is empty or too short to read.");
  const raw = await llmJson(cfg, buildSyllabusPrompt(courseLabel, text), RawSchema, fetchImpl);
  return cleanExtraction(raw);
}
