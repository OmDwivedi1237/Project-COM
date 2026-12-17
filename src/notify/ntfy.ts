import type { Db } from "../db/db";
import { getCourse, getTask, listBlocks, setBlockNotified } from "../db/repo";
import type { Block } from "../lib/types";
import { fmtTime } from "../lib/time";
import { httpFetch, type FetchLike } from "../platform/http";

/**
 * Phone notifications via ntfy (https://ntfy.sh): install the ntfy app, subscribe to your
 * random topic. Each study block is sent ahead of time as a *scheduled* message, so it
 * arrives even when the laptop is closed. The block id doubles as the ntfy sequence id,
 * which lets a re-plan cancel exactly the pings that moved.
 */
export interface NtfyConfig {
  server: string;
  topic: string;
}

export interface NtfyMessage {
  title: string;
  message: string;
  click?: string;
  at?: Date;
  sequenceId?: string;
  tags?: string[];
}

/** ntfy.sh accepts scheduled delivery up to 3 days out; stay safely inside that. */
export const NTFY_WINDOW_HOURS = 70;

const base = (cfg: NtfyConfig) => cfg.server.replace(/\/+$/, "");

export function randomTopic(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(12));
  return "com-" + Array.from(bytes, (b) => b.toString(36).padStart(2, "0")).join("").slice(0, 20);
}

export async function ntfyPublish(cfg: NtfyConfig, msg: NtfyMessage, fetchImpl: FetchLike = httpFetch): Promise<void> {
  const body: Record<string, unknown> = { topic: cfg.topic, title: msg.title, message: msg.message };
  if (msg.click) body.click = msg.click;
  if (msg.tags) body.tags = msg.tags;
  if (msg.sequenceId) body.sequence_id = msg.sequenceId;
  if (msg.at) body.delay = String(Math.floor(msg.at.getTime() / 1000));
  const res = await fetchImpl(base(cfg), {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`ntfy ${res.status}: ${(await res.text().catch(() => "")).slice(0, 200)}`);
}

export async function ntfyCancel(cfg: NtfyConfig, sequenceId: string, fetchImpl: FetchLike = httpFetch): Promise<void> {
  const res = await fetchImpl(`${base(cfg)}/${encodeURIComponent(cfg.topic)}/${encodeURIComponent(sequenceId)}`, {
    method: "DELETE",
  });
  if (!res.ok && res.status !== 404) throw new Error(`ntfy cancel ${res.status}`);
}

export interface NotifySyncResult {
  sent: number;
  cancelled: number;
  errors: string[];
}

/** Cancel pings for blocks the re-plan removed; schedule pings for upcoming blocks that don't have one. */
export async function syncNotifications(
  db: Db,
  cfg: NtfyConfig,
  removed: Block[],
  now = new Date(),
  fetchImpl: FetchLike = httpFetch,
): Promise<NotifySyncResult> {
  const out: NotifySyncResult = { sent: 0, cancelled: 0, errors: [] };
  for (const b of removed) {
    if (!b.notified) continue;
    try {
      await ntfyCancel(cfg, b.id, fetchImpl);
      out.cancelled++;
    } catch (e) {
      out.errors.push((e as Error).message);
    }
  }
  const from = new Date(now.getTime() + 60_000).toISOString();
  const to = new Date(now.getTime() + NTFY_WINDOW_HOURS * 3600_000).toISOString();
  const pending = await listBlocks(db, `status = 'planned' AND notified = 0 AND start_at > $1 AND start_at < $2`, [from, to]);
  for (const b of pending) {
    const task = await getTask(db, b.task_id);
    if (!task) continue;
    const course = task.course_id != null ? await getCourse(db, task.course_id) : null;
    const linkLines = task.links.slice(0, 3).map((l) => `• ${l.title}`).join("\n");
    try {
      await ntfyPublish(
        cfg,
        {
          title: `Study now: ${course ? course.code + " – " : ""}${task.title}`.slice(0, 120),
          message: `${fmtTime(b.start_at)}–${fmtTime(b.end_at)}${task.note ? `\n${task.note}` : ""}${linkLines ? `\n${linkLines}` : ""}`,
          click: task.links[0]?.url ?? task.html_url ?? undefined,
          at: new Date(b.start_at),
          sequenceId: b.id,
          tags: ["books"],
        },
        fetchImpl,
      );
      await setBlockNotified(db, b.id, 1);
      out.sent++;
    } catch (e) {
      out.errors.push((e as Error).message);
      break; // server unreachable: stop and retry on the next re-plan
    }
  }
  return out;
}
