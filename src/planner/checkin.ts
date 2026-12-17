import type { Db } from "../db/db";
import { getCourse, getTask, listBlocks, setBlockStatus, setTaskStatus } from "../db/repo";
import type { Block, Task } from "../lib/types";

export interface Checkin {
  block: Block;
  task: Task | null;
  courseCode: string | null;
}

/** Blocks that have ended but the user hasn't said whether they did them. */
export async function pendingCheckins(db: Db, now = new Date()): Promise<Checkin[]> {
  const blocks = await listBlocks(db, `status = 'planned' AND end_at <= $1`, [now.toISOString()]);
  const out: Checkin[] = [];
  for (const block of blocks) {
    const task = await getTask(db, block.task_id);
    const course = task?.course_id != null ? await getCourse(db, task.course_id) : null;
    out.push({ block, task, courseCode: course?.code ?? null });
  }
  return out;
}

export type CheckinAction = "done" | "finished" | "reschedule" | "drop";

/**
 * done       — did this block, task continues
 * finished   — did it and the whole task is complete
 * reschedule — didn't do it; its minutes go back into the plan
 * drop       — didn't do it and don't want to (task dropped)
 * Caller re-plans afterwards.
 */
export async function resolveCheckin(db: Db, blockId: string, taskId: string, action: CheckinAction): Promise<void> {
  if (action === "done" || action === "finished") await setBlockStatus(db, blockId, "done");
  else await setBlockStatus(db, blockId, "skipped");
  if (action === "finished") await setTaskStatus(db, taskId, "done");
  if (action === "drop") await setTaskStatus(db, taskId, "dropped");
}
