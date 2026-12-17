import type { Db } from "../db/db";
import { deleteBlock, insertBlock, listBlocks, listMeetingsBetween, listTasks, setSetting } from "../db/repo";
import type { Availability, Block, Task } from "../lib/types";
import { addDays, addMinutes, minutesBetween, shortHash } from "../lib/time";
import { insideAny, overlapsAny, schedule, studyWindows, type Interval, type PlanTask } from "./scheduler";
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
  /** true when existing blocks had to be moved to make everything fit */
  full: boolean;
}

export const blockId = (taskId: string, start: Date, end: Date) =>
  `b${shortHash(`${taskId}|${start.toISOString()}|${end.toISOString()}`)}`;

export function taskPriority(t: Task): number {
  return (t.points ?? 0) + (t.kind === "exam" ? 100 : 0) + (t.kind === "catchup" ? 50 : 0);
}

/**
 * Update the plan. Past/running blocks and anything marked done/skipped are never touched.
 *
 * Stable by default: future blocks that are still valid stay exactly where they are and only
 * new/remaining work gets placed, so phone pings aren't cancelled and re-sent on every change.
 * If that leaves something that can't fit before its deadline, it falls back to rebuilding
 * every future block (a "full" re-plan). Pass { full: true } to force that.
 */
export async function replan(db: Db, availability: Availability, now = new Date(), opts: { full?: boolean } = {}): Promise<ReplanResult> {
  const nowIso = now.toISOString();
  const tasks = await listTasks(db, `status = 'open' AND due_at IS NOT NULL AND due_at > $1`, [nowIso]);
  const blocks = await listBlocks(db);

  // Work already done (or presumed done until the user checks in).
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

  const need = new Map(tasks.map((t) => [t.id, (t.est_minutes ?? defaultEstimate(t)) - (credited.get(t.id) ?? 0)]));

  const plan = (keep: Block[]) => {
    const keptMinutes = new Map<string, number>();
    const keptBusy: Interval[] = [];
    for (const b of keep) {
      const s = new Date(b.start_at), e = new Date(b.end_at);
      keptMinutes.set(b.task_id, (keptMinutes.get(b.task_id) ?? 0) + minutesBetween(s, e));
      keptBusy.push({ start: addMinutes(s, -availability.breakMinutes), end: addMinutes(e, availability.breakMinutes) });
    }
    const planTasks: PlanTask[] = tasks.map((t) => ({
      id: t.id,
      dueAt: new Date(t.due_at!),
      minutes: (need.get(t.id) ?? 0) - (keptMinutes.get(t.id) ?? 0),
      priority: taskPriority(t),
    }));
    return schedule({ now, tasks: planTasks, busy: [...busy, ...keptBusy], availability });
  };

  let kept = opts.full ? [] : validBlocks(futurePlanned, tasks, need, busy, studyWindows(availability, now));
  let result = plan(kept);
  let full = Boolean(opts.full);
  if (result.unfit.length && kept.length) {
    kept = [];
    result = plan(kept);
    full = true;
  }

  const newBlocks: Block[] = [
    ...kept,
    ...result.blocks.map((b) => ({
      id: blockId(b.taskId, b.start, b.end),
      task_id: b.taskId,
      start_at: b.start.toISOString(),
      end_at: b.end.toISOString(),
      status: "planned" as const,
      notified: 0,
    })),
  ];
  const oldIds = new Set(futurePlanned.map((b) => b.id));
  const newIds = new Set(newBlocks.map((b) => b.id));
  const removed = futurePlanned.filter((b) => !newIds.has(b.id));
  const added = newBlocks.filter((b) => !oldIds.has(b.id));
  for (const b of removed) await deleteBlock(db, b.id);
  for (const b of added) await insertBlock(db, b);

  const titles = new Map(tasks.map((t) => [t.id, t.title]));
  const unfit = result.unfit.map((u) => ({ ...u, title: titles.get(u.taskId) ?? u.taskId }));
  await setSetting(db, "last_unfit", JSON.stringify(unfit));
  return { added, removed, unfit, total: newBlocks.length, full };
}

/** Existing future blocks that still make sense: open task, still needed, before due, in study hours, not clashing. */
function validBlocks(future: Block[], tasks: Task[], need: Map<string, number>, busy: Interval[], windows: Interval[]): Block[] {
  const due = new Map(tasks.map((t) => [t.id, new Date(t.due_at!)]));
  const used = new Map<string, number>();
  const kept: Block[] = [];
  for (const b of [...future].sort((a, c) => a.start_at.localeCompare(c.start_at))) {
    const s = new Date(b.start_at), e = new Date(b.end_at);
    const len = minutesBetween(s, e);
    const d = due.get(b.task_id);
    const left = (need.get(b.task_id) ?? 0) - (used.get(b.task_id) ?? 0);
    if (!d || e > d || left <= 0 || len > left + 5) continue;
    if (overlapsAny(s, e, busy) || !insideAny(s, e, windows)) continue;
    if (overlapsAny(s, e, kept.map((k) => ({ start: new Date(k.start_at), end: new Date(k.end_at) })))) continue;
    kept.push(b);
    used.set(b.task_id, (used.get(b.task_id) ?? 0) + len);
  }
  return kept;
}
