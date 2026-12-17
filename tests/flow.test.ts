import { describe, expect, it } from "vitest";
import { fakeFetch, memDb } from "./helpers";
import { CanvasClient } from "../src/canvas/client";
import { syncCanvas } from "../src/sync/sync";
import { listBlocks, listMeetings, getTask, replaceMeetings, setTaskEstimate } from "../src/db/repo";
import { generateMeetings } from "../src/attendance/meetings";
import { markMissed } from "../src/attendance/missed";
import { replan } from "../src/planner/replan";
import { syncNotifications } from "../src/notify/ntfy";
import { pendingCheckins, resolveCheckin } from "../src/planner/checkin";
import { DEFAULT_AVAILABILITY } from "../src/lib/types";

const BASE = "https://canvas.test";
// "Now" = Wed 2026-09-09 08:00 local
const NOW = new Date(2026, 8, 9, 8, 0);

function canvasRoutes(url: string) {
  const path = url.replace(`${BASE}/api/v1/`, "").split("?")[0];
  if (path === "courses") return { json: [{ id: 1, name: "General Chemistry", course_code: "CHEM 101", syllabus_body: "<p>Syllabus</p>" }] };
  if (path === "courses/1/assignments" && !url.includes("page=2"))
    return {
      json: [{ id: 11, name: "Problem Set 2", description: "<p>Do it</p>", due_at: new Date(2026, 8, 11, 23, 59).toISOString(), points_possible: 20, html_url: `${BASE}/courses/1/assignments/11`, submission: { workflow_state: "unsubmitted" } }],
      headers: { link: `<${BASE}/api/v1/courses/1/assignments?page=2>; rel="next"` },
    };
  if (path === "courses/1/assignments")
    return { json: [{ id: 12, name: "Problem Set 1", description: null, due_at: new Date(2026, 8, 4, 23, 59).toISOString(), points_possible: 20, html_url: `${BASE}/courses/1/assignments/12`, submission: { workflow_state: "graded" } }] };
  if (path === "courses/1/files") return { json: [{ id: 101, display_name: "Lecture 04.pdf", url: `${BASE}/files/101/download` }, { id: 102, display_name: "Lecture 14.pdf", url: `${BASE}/files/102/download` }] };
  if (path === "courses/1/modules") return { json: [{ id: 1, name: "Week 2", items: [{ id: 501, title: "L04 recording notes", type: "Page", html_url: `${BASE}/courses/1/pages/l04` }] }] };
  return { status: 404, json: { error: "nope" } };
}

describe("sync → missed lecture → replan → phone notifications", () => {
  it("runs the whole alpha loop against fakes", async () => {
    const db = await memDb();
    const canvas = fakeFetch(canvasRoutes);
    const sync = await syncCanvas(db, new CanvasClient(BASE, "tok", canvas.fn));
    expect(sync).toMatchObject({ courses: 1, assignments: 2, materials: 3, warnings: [] });
    expect(canvas.calls.some((c) => c.url.includes("page=2"))).toBe(true); // pagination followed
    expect((await getTask(db, "canvas-12"))?.status).toBe("done"); // graded -> done

    // Class schedule MWF 10:00-10:50 from Aug 31 (Mon Sep 7 holiday): Sep 9 is lecture 4.
    await replaceMeetings(db, 1, generateMeetings({ course_id: 1, days: [1, 3, 5], start_time: "10:00", end_time: "10:50", term_start: "2026-08-31", term_end: "2026-12-11", no_class_dates: ["2026-09-07"] }));
    const lecture4 = (await listMeetings(db, 1)).find((m) => m.lecture_number === 4)!;
    expect(lecture4.date).toBe("2026-09-09");

    const missed = await markMissed(db, lecture4.id, new Date(2026, 8, 9, 12, 0));
    expect(missed.slidesFound).toBe(2); // "Lecture 04.pdf" + "L04 recording notes", not "Lecture 14"
    expect(missed.task.links[0].title).toBe("Lecture 04.pdf");
    // due before the next class (Fri Sep 11 10:00)
    expect(new Date(missed.task.due_at!)).toEqual(new Date(2026, 8, 11, 10, 0));

    await setTaskEstimate(db, "canvas-11", 90, "user");
    const plan = await replan(db, DEFAULT_AVAILABILITY, NOW);
    expect(plan.unfit).toEqual([]);
    const blocks = await listBlocks(db);
    const catchup = blocks.filter((b) => b.task_id === missed.task.id);
    expect(catchup.reduce((s, b) => s + (new Date(b.end_at).getTime() - new Date(b.start_at).getTime()) / 60000, 0)).toBe(60);
    // No block overlaps a class meeting.
    const meetings = await listMeetings(db, 1);
    for (const b of blocks) for (const m of meetings) expect(b.end_at <= m.start_at || b.start_at >= m.end_at).toBe(true);

    // Replanning with nothing changed keeps identical blocks (stable ids -> no ntfy churn).
    const again = await replan(db, DEFAULT_AVAILABILITY, NOW);
    expect(again.added).toEqual([]);
    expect(again.removed).toEqual([]);

    // Phone pings: scheduled with the block id as sequence id and a unix delay.
    const ntfy = fakeFetch(() => ({ json: { id: "x" } }));
    const n = await syncNotifications(db, { server: "https://ntfy.test", topic: "t1" }, [], NOW, ntfy.fn);
    expect(n.sent).toBe(blocks.length);
    const first = ntfy.calls[0].body as Record<string, string>;
    expect(first.topic).toBe("t1");
    expect(first.sequence_id).toBe(blocks[0].id);
    expect(Number(first.delay)).toBe(Math.floor(new Date(blocks[0].start_at).getTime() / 1000));

    // Skip the first block -> its minutes are rescheduled; old moved pings get cancelled.
    const later = new Date(new Date(blocks[0].end_at).getTime() + 60_000);
    const pending = await pendingCheckins(db, later);
    expect(pending).toHaveLength(1);
    await resolveCheckin(db, pending[0].block.id, pending[0].block.task_id, "reschedule");
    const re = await replan(db, DEFAULT_AVAILABILITY, later);
    expect(re.unfit).toEqual([]);
    const ntfy2 = fakeFetch(() => ({ json: {} }));
    await syncNotifications(db, { server: "https://ntfy.test", topic: "t1" }, re.removed, later, ntfy2.fn);
    expect(ntfy2.calls.filter((c) => c.method === "DELETE").length).toBe(re.removed.length);
    const skippedTask = pending[0].block.task_id;
    const planned = (await listBlocks(db, `status = 'planned' AND task_id = $1`, [skippedTask]));
    expect(planned.length).toBeGreaterThan(0);
  });
});
