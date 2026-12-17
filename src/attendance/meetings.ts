import type { Meeting, MeetingPattern } from "../lib/types";
import { atLocalTime, parseLocalDate, toLocalDateStr, addDays } from "../lib/time";

/**
 * Expand a weekly lecture pattern into dated class meetings, skipping no-class dates.
 * Lecture numbers count up from 1 in date order, which is what numbered slides ("Lecture 7") follow.
 */
export function generateMeetings(p: MeetingPattern): Omit<Meeting, "status">[] {
  const out: Omit<Meeting, "status">[] = [];
  if (!p.days.length) return out;
  const skip = new Set(p.no_class_dates);
  const end = parseLocalDate(p.term_end);
  let n = 0;
  for (let d = parseLocalDate(p.term_start); d <= end && out.length < 400; d = addDays(d, 1)) {
    if (!p.days.includes(d.getDay())) continue;
    const date = toLocalDateStr(d);
    if (skip.has(date)) continue;
    n++;
    out.push({
      id: `m-${p.course_id}-${date}`,
      course_id: p.course_id,
      date,
      start_at: atLocalTime(date, p.start_time).toISOString(),
      end_at: atLocalTime(date, p.end_time).toISOString(),
      lecture_number: n,
    });
  }
  return out;
}

export interface AttendanceSummary {
  held: number; // meetings already over
  attended: number;
  missed: number;
  upcoming: number;
}

/** Past meetings count as attended unless marked missed (you only report absences). */
export function attendanceSummary(meetings: Meeting[], now = new Date()): AttendanceSummary {
  let held = 0, missed = 0, upcoming = 0;
  for (const m of meetings) {
    if (new Date(m.end_at) <= now) {
      held++;
      if (m.status === "missed") missed++;
    } else {
      upcoming++;
    }
  }
  return { held, attended: held - missed, missed, upcoming };
}
