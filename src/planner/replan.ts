import type { Db } from "../db/db";
import { deleteBlock, insertBlock, listBlocks, listMeetingsBetween, listTasks, setSetting } from "../db/repo";
import type { Availability, Block, Task } from "../lib/types";
import { addDays, minutesBetween, shortHash } from "../lib/time";
import { schedule, type Interval, type PlanTask } from "./scheduler";
import { defaultEstimate } from "./estimate";

export interface UnfitInfo {
  taskId: string;
  title: string;
  minutesShort: number;
}

export interface ReplanResult {
  added: Block[];
  removed: Block[];
  unfit: UnfitInfo[];
  total: number;
}

export const blockId = (taskId: string, start: Date, end: Date) =>
  `b${shortHash(`${taskId}|${start.toISOString()}|${end.toISOString()}`)}`;

export function taskPriority(t: Task): number {
  return (t.points ?? 0) + (t.kind === "exam" ? 100 : 0) + (t.kind === "catchup" ? 50 : 0);
}

/**
 * Rebuild all future planned blocks. Past/running blocks and anything already marked
 * done/skipped are left alone. Unchanged blocks keep their id (so their phone
 * notification stays valid); only the diff is written.
 */
export async function replan(db: Db, availability: Availability, now = new Date()): Promise<ReplanResult> {
  const nowIso = now.toISOString();
  const tasks = await listTasks(db, `status = 'open' AND due_at IS NOT NULL AND due_at > $1`, [nowIso]);
  const blocks = await listBlocks(db);

  // Credit work already done (or presumed done until the user checks in).
  const credited = new Map<string, number>();
  const busy: Interval[] = [];
  const futurePlanned: Block[] = [];
  for (const b of blocks) {
    const start = new Date(b.start_at), end = new Date(b.end_at);
    const started = start < now;
    if (b.status === "done" || (b.status === "planned" && started)) {
      credited.set(b.task_id, (credited.get(b.task_id) ?? 0) + minutesBetween(start, end));
    }
    if (b.status === "planned" && started && end > now) busy.push({ start, end }); // running right now
    if (b.status === "planned" && !started) futurePlanned.push(b);
  }

  const horizonEnd = addDays(now, availability.horizonDays + 1);
  for (const m of await listMeetingsBetween(db, nowIso, horizonEnd.toISOString())) {
    busy.push({ start: new Date(m.start_at), end: new Date(m.end_at) });
  }

  const planTasks: PlanTask[] = tasks.map((t) => ({
    id: t.id,
    dueAt: new Date(t.due_at!),
    minutes: (t.est_minutes ?? defaultEstimate(t)) - (credited.get(t.id) ?? 0),
    priority: taskPriority(t),
  }));

  const result = schedule({ now, tasks: planTasks, busy, availability });

  const newBlocks: Block[] = result.blocks.map((b) => ({
    id: blockId(b.taskId, b.start, b.end),
    task_id: b.taskId,
    start_at: b.start.toISOString(),
    end_at: b.end.toISOString(),
    status: "planned",
    notified: 0,
  }));
  const oldIds = new Set(futurePlanned.map((b) => b.id));
  const newIds = new Set(newBlocks.map((b) => b.id));
  const removed = futurePlanned.filter((b) => !newIds.has(b.id));
  const added = newBlocks.filter((b) => !oldIds.has(b.id));
  for (const b of removed) await deleteBlock(db, b.id);
  for (const b of added) await insertBlock(db, b);

  const titles = new Map(tasks.map((t) => [t.id, t.title]));
  const unfit = result.unfit.map((u) => ({ ...u, title: titles.get(u.taskId) ?? u.taskId }));
  await setSetting(db, "last_unfit", JSON.stringify(unfit));
  return { added, removed, unfit, total: newBlocks.length };
}
