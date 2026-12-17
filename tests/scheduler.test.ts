import { describe, expect, it } from "vitest";
import { schedule, subtract, studyWindows, type PlanTask } from "../src/planner/scheduler";
import { DEFAULT_AVAILABILITY, type Availability } from "../src/lib/types";
import { minutesBetween } from "../src/lib/time";

// Wed 2026-09-09 08:00 local
const NOW = new Date(2026, 8, 9, 8, 0);
const av: Availability = {
  ...DEFAULT_AVAILABILITY,
  windows: { 0: null, 1: { start: "09:00", end: "12:00" }, 2: { start: "09:00", end: "12:00" }, 3: { start: "09:00", end: "12:00" },
    4: { start: "09:00", end: "12:00" }, 5: { start: "09:00", end: "12:00" }, 6: null },
  maxBlockMinutes: 50, minBlockMinutes: 25, breakMinutes: 10, bufferHours: 12, horizonDays: 14,
};
const at = (d: number, h: number, m = 0) => new Date(2026, 8, d, h, m);
const task = (id: string, due: Date, minutes: number, priority = 0): PlanTask => ({ id, dueAt: due, minutes, priority });

describe("studyWindows / subtract", () => {
  it("starts today's window no earlier than now", () => {
    const w = studyWindows(av, at(9, 10, 2));
    expect(w[0].start).toEqual(at(9, 10, 5)); // rounded up to 5 min
    expect(w[0].end).toEqual(at(9, 12));
  });
  it("removes busy time from free time", () => {
    const out = subtract([{ start: at(9, 9), end: at(9, 12) }], [{ start: at(9, 10), end: at(9, 11) }]);
    expect(out).toEqual([{ start: at(9, 9), end: at(9, 10) }, { start: at(9, 11), end: at(9, 12) }]);
  });
});

describe("schedule", () => {
  it("places earliest deadline first", () => {
    const r = schedule({ now: NOW, busy: [], availability: av, tasks: [task("late", at(14, 23), 50), task("early", at(11, 23), 50)] });
    expect(r.blocks[0].taskId).toBe("early");
    expect(r.unfit).toEqual([]);
  });

  it("splits long work into blocks of at most maxBlockMinutes with breaks", () => {
    const r = schedule({ now: NOW, busy: [], availability: av, tasks: [task("essay", at(14, 23), 120)] });
    const lens = r.blocks.map((b) => minutesBetween(b.start, b.end));
    expect(lens).toEqual([50, 35, 35]); // no tiny 20-min leftover
    expect(minutesBetween(r.blocks[0].end, r.blocks[1].start)).toBe(10);
  });

  it("splits 60 minutes evenly instead of 50+10", () => {
    const r = schedule({ now: NOW, busy: [], availability: av, tasks: [task("c", at(14, 23), 60)] });
    expect(r.blocks.map((b) => minutesBetween(b.start, b.end))).toEqual([30, 30]);
  });

  it("avoids busy intervals (class meetings)", () => {
    const busy = [{ start: at(9, 9), end: at(9, 11) }];
    const r = schedule({ now: NOW, busy, availability: av, tasks: [task("t", at(14, 23), 50)] });
    expect(r.blocks[0].start >= at(9, 11)).toBe(true);
  });

  it("finishes bufferHours before the deadline when possible", () => {
    // due Thu 10th 10:00; buffer 12h -> must be done by Wed 9th 22:00 -> Wed morning
    const r = schedule({ now: NOW, busy: [], availability: av, tasks: [task("t", at(10, 10), 50)] });
    expect(r.blocks[0].start).toEqual(at(9, 9));
  });

  it("falls back to inside the buffer, then flags what cannot fit", () => {
    // Only 3h/day available; 400 min due tomorrow noon cannot fit.
    const r = schedule({ now: NOW, busy: [], availability: av, tasks: [task("big", at(10, 12), 400)] });
    const placed = r.blocks.reduce((s, b) => s + minutesBetween(b.start, b.end), 0);
    expect(placed).toBeGreaterThan(0);
    expect(r.unfit).toEqual([{ taskId: "big", minutesShort: 400 - placed }]);
  });

  it("ignores past-due and zero-minute tasks, and is deterministic", () => {
    const tasks = [task("past", at(8, 9), 60), task("zero", at(12, 9), 0), task("a", at(12, 9), 30), task("b", at(12, 9), 30, 5)];
    const r1 = schedule({ now: NOW, busy: [], availability: av, tasks });
    const r2 = schedule({ now: NOW, busy: [], availability: av, tasks: [...tasks].reverse() });
    expect(r1).toEqual(r2);
    expect(r1.blocks.map((b) => b.taskId)).toEqual(["b", "a"]); // same due -> higher priority first
  });
});
