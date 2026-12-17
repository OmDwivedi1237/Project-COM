import type { Availability } from "../lib/types";
import { addDays, addMinutes, atLocalTime, minutesBetween, toLocalDateStr } from "../lib/time";

/**
 * Deterministic study-block scheduler. Pure function: same input, same plan.
 * The LLM never places blocks; it only supplies effort estimates upstream.
 */

export interface PlanTask {
  id: string;
  dueAt: Date;
  minutes: number; // remaining work
  priority: number; // tie-breaker, higher first
}

export interface Interval {
  start: Date;
  end: Date;
}

export interface PlannedBlock {
  taskId: string;
  start: Date;
  end: Date;
}

export interface Unfit {
  taskId: string;
  minutesShort: number;
}

export interface PlanResult {
  blocks: PlannedBlock[];
  unfit: Unfit[];
}

/** Study windows from the availability rules, between `from` and `from + horizonDays`. */
export function studyWindows(av: Availability, from: Date): Interval[] {
  const out: Interval[] = [];
  for (let i = 0; i <= av.horizonDays; i++) {
    const day = addDays(new Date(from.getFullYear(), from.getMonth(), from.getDate()), i);
    const w = av.windows[day.getDay()];
    if (!w) continue;
    const ds = toLocalDateStr(day);
    let start = atLocalTime(ds, w.start);
    const end = atLocalTime(ds, w.end);
    if (end <= from) continue;
    if (start < from) start = roundUp(from, 5);
    if (end > start) out.push({ start, end });
  }
  return out;
}

/** True if [start,end) lies entirely inside one of the intervals. */
export function insideAny(start: Date, end: Date, intervals: Interval[]): boolean {
  return intervals.some((w) => start >= w.start && end <= w.end);
}

export function overlapsAny(start: Date, end: Date, intervals: Interval[]): boolean {
  return intervals.some((b) => start < b.end && end > b.start);
}

const roundUp = (d: Date, mins: number) => {
  const ms = mins * 60_000;
  return new Date(Math.ceil(d.getTime() / ms) * ms);
};

/** Subtract busy intervals from free intervals. Both inputs may be unsorted. */
export function subtract(free: Interval[], busy: Interval[]): Interval[] {
  const sortedBusy = [...busy].sort((a, b) => a.start.getTime() - b.start.getTime());
  const out: Interval[] = [];
  for (const f of free) {
    let pieces: Interval[] = [{ start: f.start, end: f.end }];
    for (const b of sortedBusy) {
      const next: Interval[] = [];
      for (const p of pieces) {
        if (b.end <= p.start || b.start >= p.end) {
          next.push(p);
          continue;
        }
        if (b.start > p.start) next.push({ start: p.start, end: b.start });
        if (b.end < p.end) next.push({ start: b.end, end: p.end });
      }
      pieces = next;
    }
    out.push(...pieces);
  }
  return out.sort((a, b) => a.start.getTime() - b.start.getTime());
}

export interface ScheduleInput {
  now: Date;
  tasks: PlanTask[];
  busy: Interval[];
  availability: Availability;
}

export function schedule({ now, tasks, busy, availability: av }: ScheduleInput): PlanResult {
  // Mutable free list; allocation shrinks/splits these slots.
  let free = subtract(studyWindows(av, now), busy).filter((s) => minutesBetween(s.start, s.end) >= Math.min(av.minBlockMinutes, 15));
  const blocks: PlannedBlock[] = [];
  const unfit: Unfit[] = [];

  const ordered = tasks
    .filter((t) => t.minutes > 0 && t.dueAt > now)
    .sort((a, b) => a.dueAt.getTime() - b.dueAt.getTime() || b.priority - a.priority || a.id.localeCompare(b.id));

  for (const t of ordered) {
    let remaining = t.minutes;
    // Pass 1: finish `bufferHours` before the deadline. Pass 2: anything before the deadline.
    const softDeadline = addMinutes(t.dueAt, -av.bufferHours * 60);
    for (const deadline of [softDeadline, t.dueAt]) {
      if (remaining <= 0) break;
      const res = allocate(free, deadline, remaining, av, t.id);
      free = res.free;
      blocks.push(...res.blocks);
      remaining = res.remaining;
    }
    if (remaining > 0) unfit.push({ taskId: t.id, minutesShort: remaining });
  }
  blocks.sort((a, b) => a.start.getTime() - b.start.getTime());
  return { blocks, unfit };
}

function allocate(free: Interval[], deadline: Date, minutes: number, av: Availability, taskId: string) {
  const blocks: PlannedBlock[] = [];
  const nextFree: Interval[] = [];
  let remaining = minutes;
  for (const slot of free) {
    if (remaining <= 0 || slot.start >= deadline) {
      nextFree.push(slot);
      continue;
    }
    let cursor = slot.start;
    const usableEnd = slot.end < deadline ? slot.end : deadline;
    while (remaining > 0) {
      const room = minutesBetween(cursor, usableEnd);
      let want = Math.min(remaining, av.maxBlockMinutes);
      // Avoid a tiny trailing block (e.g. 60 min -> 30+30, not 50+10).
      if (remaining > av.maxBlockMinutes && remaining - av.maxBlockMinutes < av.minBlockMinutes)
        want = Math.ceil(remaining / 2 / 5) * 5;
      // Don't create tiny fragments unless it's the last bit of the task.
      const minLen = Math.min(av.minBlockMinutes, remaining);
      if (room < minLen) break;
      const len = Math.min(want, room);
      const end = addMinutes(cursor, len);
      blocks.push({ taskId, start: cursor, end });
      remaining -= len;
      cursor = addMinutes(end, av.breakMinutes);
      if (cursor >= usableEnd) break;
    }
    if (cursor < slot.end) nextFree.push({ start: cursor, end: slot.end });
  }
  return { free: nextFree, blocks, remaining };
}
