import { describe, expect, it } from "vitest";
import { attendanceSummary, generateMeetings } from "../src/attendance/meetings";
import type { Meeting } from "../src/lib/types";

describe("generateMeetings", () => {
  const ms = generateMeetings({
    course_id: 5, days: [1, 3, 5], start_time: "10:00", end_time: "10:50",
    term_start: "2026-08-31", term_end: "2026-09-13", no_class_dates: ["2026-09-07"], // Labor Day (Mon)
  });
  it("creates MWF meetings, skipping holidays, numbered in order", () => {
    expect(ms.map((m) => m.date)).toEqual(["2026-08-31", "2026-09-02", "2026-09-04", "2026-09-09", "2026-09-11"]);
    expect(ms.map((m) => m.lecture_number)).toEqual([1, 2, 3, 4, 5]);
  });
  it("uses local class times", () => {
    const d = new Date(ms[0].start_at);
    expect([d.getHours(), d.getMinutes()]).toEqual([10, 0]);
    expect(ms[0].id).toBe("m-5-2026-08-31");
  });
  it("summarizes attendance: past meetings count as attended unless marked missed", () => {
    const withStatus = ms.map((m, i) => ({ ...m, status: i === 1 ? "missed" : "unmarked" })) as Meeting[];
    expect(attendanceSummary(withStatus, new Date(2026, 8, 5))).toEqual({ held: 3, attended: 2, missed: 1, upcoming: 2 });
  });
});
