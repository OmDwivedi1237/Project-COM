import { describe, expect, it } from "vitest";
import { memDb } from "./helpers";
import { listBlocks, upsertTask } from "../src/db/repo";
import { replan } from "../src/planner/replan";
import { DEFAULT_AVAILABILITY, type Availability, type Task } from "../src/lib/types";

const NOW = new Date(2026, 8, 9, 8, 0); // Wed 08:00
const at = (d: number, h: number, m = 0) => new Date(2026, 8, d, h, m);
const av: Availability = {
  ...DEFAULT_AVAILABILITY,
  windows: { 0: null, 1: { start: "09:00", end: "12:00" }, 2: { start: "09:00", end: "12:00" }, 3: { start: "09:00", end: "12:00" },
    4: { start: "09:00", end: "12:00" }, 5: { start: "09:00", end: "12:00" }, 6: null },
  bufferHours: 0,
};
const task = (id: string, due: Date, est: number, kind: Task["kind"] = "assignment"): Task => ({
  id, course_id: 1, source: "canvas", kind, title: id, description: null, due_at: due.toISOString(), points: 10,
  html_url: null, est_minutes: est, est_source: "user", status: "open", links: [], note: null,
});

describe("stable re-planning", () => {
  it("adding a task keeps existing blocks where they are (no phone-ping churn)", async () => {
    const db = await memDb();
    await upsertTask(db, task("a", at(11, 23), 100));
    await upsertTask(db, task("b", at(14, 23), 100));
    const first = await replan(db, av, NOW);
    const before = (await listBlocks(db)).map((b) => b.id);

    await upsertTask(db, task("urgent-but-fits", at(10, 23), 60, "catchup"));
    const second = await replan(db, av, NOW);
    expect(second.full).toBe(false);
    expect(second.removed).toEqual([]);
    expect(second.added.every((b) => b.task_id === "urgent-but-fits")).toBe(true);
    expect((await listBlocks(db)).map((b) => b.id)).toEqual(expect.arrayContaining(before));
    expect(first.unfit).toEqual([]);
    expect(second.unfit).toEqual([]);
  });

  it("falls back to a full re-plan when the new task only fits by moving others", async () => {
    const db = await memDb();
    // "later" fills Wed+Thu mornings under a stable plan; "urgent" due Thu noon then needs that room.
    await upsertTask(db, task("later", at(14, 23), 300));
    await replan(db, av, NOW);
    await upsertTask(db, task("urgent", at(10, 12), 150, "catchup"));
    const r = await replan(db, av, NOW);
    expect(r.full).toBe(true);
    expect(r.unfit).toEqual([]);
    const urgent = (await listBlocks(db)).filter((b) => b.task_id === "urgent");
    expect(urgent.every((b) => new Date(b.end_at) <= at(10, 12))).toBe(true);
  });

  it("drops blocks of tasks that were completed or dropped", async () => {
    const db = await memDb();
    await upsertTask(db, task("x", at(14, 23), 100));
    await replan(db, av, NOW);
    await upsertTask(db, { ...task("x", at(14, 23), 100), status: "done" });
    const r = await replan(db, av, NOW);
    expect(r.total).toBe(0);
    expect(r.removed.length).toBeGreaterThan(0);
  });
});
