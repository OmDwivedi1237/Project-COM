import { useEffect, useMemo, useState } from "react";
import { useApp, describeChange } from "./AppContext";
import { getJsonSetting, listBlocks, listCourses, listMeetingsBetween, listTasks } from "../db/repo";
import { afterChange } from "../app/actions";
import type { UnfitInfo } from "../planner/replan";
import type { Block, Course, Meeting, Task } from "../lib/types";
import { addDays, fmtDateTime, fmtTime, startOfWeek, toLocalDateStr, WEEKDAYS } from "../lib/time";
import { LinkList } from "./Links";

interface WeekData {
  meetings: Meeting[];
  blocks: Block[];
  tasks: Map<string, Task>;
  courses: Map<number, Course>;
  upcoming: Task[];
  unfit: UnfitInfo[];
}

export function CalendarScreen() {
  const { db, cfg, version, run, toast } = useApp();
  const [weekStart, setWeekStart] = useState(() => startOfWeek(new Date()));
  const [data, setData] = useState<WeekData | null>(null);

  useEffect(() => {
    (async () => {
      const from = weekStart.toISOString();
      const to = addDays(weekStart, 7).toISOString();
      const now = new Date();
      const [meetings, blocks, tasks, courses, unfit] = await Promise.all([
        listMeetingsBetween(db, from, to),
        listBlocks(db, `start_at < $1 AND end_at > $2 AND status != 'skipped'`, [to, from]),
        listTasks(db),
        listCourses(db),
        getJsonSetting<UnfitInfo[]>(db, "last_unfit", []),
      ]);
      const upcoming = tasks.filter((t) => t.status === "open" && t.due_at && new Date(t.due_at) > now && new Date(t.due_at) < addDays(now, 14));
      setData({ meetings, blocks, tasks: new Map(tasks.map((t) => [t.id, t])), courses: new Map(courses.map((c) => [c.id, c])), upcoming, unfit });
    })();
  }, [db, version, weekStart]);

  const days = useMemo(() => Array.from({ length: 7 }, (_, i) => addDays(weekStart, i)), [weekStart]);
  const today = toLocalDateStr(new Date());
  const replanNow = () => run("Re-planning…", async () => toast(describeChange(await afterChange(db, cfg, new Date(), { full: true }))));

  if (!data) return <div className="empty">Loading…</div>;
  const code = (id: number | null) => (id != null ? data.courses.get(id)?.code ?? "" : "");
  const noData = !data.courses.size;

  return (
    <div className="plan">
      <div className="toolbar">
        <button onClick={() => setWeekStart(addDays(weekStart, -7))}>‹</button>
        <button onClick={() => setWeekStart(startOfWeek(new Date()))}>This week</button>
        <button onClick={() => setWeekStart(addDays(weekStart, 7))}>›</button>
        <h2>{weekStart.toLocaleDateString([], { month: "long", day: "numeric" })} – {addDays(weekStart, 6).toLocaleDateString([], { month: "long", day: "numeric" })}</h2>
        <span className="spacer" />
        <button className="primary" onClick={replanNow}>Re-plan</button>
      </div>

      {noData && <div className="notice">No courses yet. Go to <b>Setup</b>, connect Canvas and press <b>Sync now</b>. Then add each course's class schedule from its syllabus in <b>Courses</b>.</div>}
      {data.unfit.length > 0 && (
        <div className="notice warn">
          <b>Doesn't fit before the deadline:</b>{" "}
          {data.unfit.map((u) => `${u.title} (${u.minutesShort} min short)`).join(" · ")}. Add study hours in Setup, or lower the estimate in Courses.
        </div>
      )}

      <div className="week">
        {days.map((d) => {
          const ds = toLocalDateStr(d);
          const items = [
            ...data.meetings.filter((m) => toLocalDateStr(new Date(m.start_at)) === ds).map((m) => ({ t: m.start_at, el: <MeetingCard key={m.id} m={m} code={code(m.course_id)} /> })),
            ...data.blocks.filter((b) => toLocalDateStr(new Date(b.start_at)) === ds).map((b) => ({ t: b.start_at, el: <BlockCard key={b.id} b={b} task={data.tasks.get(b.task_id)} code={code(data.tasks.get(b.task_id)?.course_id ?? null)} /> })),
          ].sort((a, b) => a.t.localeCompare(b.t));
          return (
            <div key={ds} className={`day ${ds === today ? "today" : ""}`}>
              <div className="dayhead">{WEEKDAYS[d.getDay()]} <span>{d.getDate()}</span></div>
              {items.length ? items.map((i) => i.el) : <div className="free">—</div>}
            </div>
          );
        })}
      </div>

      <h3>Due in the next 14 days</h3>
      <table className="list">
        <thead><tr><th>Due</th><th>Course</th><th>Task</th><th>Est.</th><th>Links</th></tr></thead>
        <tbody>
          {data.upcoming.map((t) => (
            <tr key={t.id}>
              <td>{fmtDateTime(t.due_at!)}</td>
              <td>{code(t.course_id)}</td>
              <td>{t.title}{t.note && <div className="hint">{t.note}</div>}</td>
              <td>{t.est_minutes ?? "?"} min</td>
              <td><LinkList links={t.links} max={2} /></td>
            </tr>
          ))}
          {!data.upcoming.length && <tr><td colSpan={5} className="hint">Nothing due. 🎉</td></tr>}
        </tbody>
      </table>
    </div>
  );
}

function MeetingCard({ m, code }: { m: Meeting; code: string }) {
  return (
    <div className={`item meeting ${m.status === "missed" ? "missed" : ""}`}>
      <div className="time">{fmtTime(m.start_at)}–{fmtTime(m.end_at)}</div>
      <div className="title">{code} · Lecture {m.lecture_number}</div>
      {m.status === "missed" && <div className="badge">missed</div>}
    </div>
  );
}

function BlockCard({ b, task, code }: { b: Block; task?: Task; code: string }) {
  return (
    <div className={`item block ${task?.kind === "catchup" ? "catchup" : ""} ${b.status}`}>
      <div className="time">{fmtTime(b.start_at)}–{fmtTime(b.end_at)} {b.status === "done" && "✓"} {b.notified ? "📱" : ""}</div>
      <div className="title">{code && <b>{code} </b>}{task?.title ?? "(removed task)"}</div>
      {task?.note && <div className="hint">{task.note}</div>}
      {task && <LinkList links={task.links} max={3} />}
    </div>
  );
}
