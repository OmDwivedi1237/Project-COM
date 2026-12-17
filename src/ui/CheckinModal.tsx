import { useEffect, useState } from "react";
import { useApp, describeChange } from "./AppContext";
import { pendingCheckins, resolveCheckin, type Checkin, type CheckinAction } from "../planner/checkin";
import { afterChange } from "../app/actions";
import { fmtDateTime } from "../lib/time";

/** "Did you do it?" — shown for study blocks that have ended without a check-in. */
export function CheckinModal() {
  const { db, cfg, version, run, toast } = useApp();
  const [pending, setPending] = useState<Checkin[]>([]);
  const [tick, setTick] = useState(0);

  useEffect(() => {
    const id = setInterval(() => setTick((t) => t + 1), 60_000);
    return () => clearInterval(id);
  }, []);
  useEffect(() => { void pendingCheckins(db).then(setPending); }, [db, version, tick]);

  const current = pending[0];
  if (!current) return null;

  const actAll = (action: "done" | "reschedule") =>
    run("Updating plan…", async () => {
      for (const p of pending) await resolveCheckin(db, p.block.id, p.block.task_id, action);
      toast(describeChange(await afterChange(db, cfg)));
    });

  const act = (action: CheckinAction) =>
    run("Updating plan…", async () => {
      await resolveCheckin(db, current.block.id, current.block.task_id, action);
      const change = await afterChange(db, cfg);
      if (action === "reschedule") toast(describeChange(change));
    });

  return (
    <div className="modal-backdrop">
      <div className="modal">
        <div className="hint">{pending.length > 1 ? `${pending.length} study blocks to check in` : "Study block check-in"}</div>
        <h2>Did you do it?</h2>
        <p>
          <b>{current.courseCode ? `${current.courseCode} · ` : ""}{current.task?.title ?? "Removed task"}</b>
          <br />
          <span className="hint">{fmtDateTime(current.block.start_at)}</span>
        </p>
        <div className="col">
          <button className="primary" onClick={() => act("done")}>Yes, did this block</button>
          <button onClick={() => act("finished")}>Yes, and the whole task is finished</button>
          <button onClick={() => act("reschedule")}>No, reschedule it</button>
          <button className="danger" onClick={() => act("drop")}>No, drop this task</button>
        </div>
        {pending.length > 1 && (
          <div className="row bulk">
            <span className="hint">All {pending.length}:</span>
            <button className="small" onClick={() => actAll("done")}>I did them all</button>
            <button className="small" onClick={() => actAll("reschedule")}>Reschedule all</button>
          </div>
        )}
      </div>
    </div>
  );
}
