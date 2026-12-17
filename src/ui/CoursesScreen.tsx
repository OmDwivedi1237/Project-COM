import { useEffect, useState } from "react";
import { useApp, describeChange } from "./AppContext";
import { getPattern, listCourses, listMaterials, listMeetings, listTasks, setTaskEstimate, setTaskStatus } from "../db/repo";
import {
  afterChange, likelyDuplicates, llmConfig, missedAndPlan, saveSyllabusReview, syllabusTextFromCanvas, unmissAndPlan,
} from "../app/actions";
import { extractSyllabus, type SyllabusExtraction, type SyllabusItem } from "../syllabus/extract";
import { pdfToText } from "../syllabus/pdf";
import { attendanceSummary } from "../attendance/meetings";
import type { Course, Meeting, MeetingPattern, Task } from "../lib/types";
import { fmtDateTime, WEEKDAYS } from "../lib/time";
import { SyllabusReview } from "./SyllabusReview";
import { ExtLink, LinkList } from "./Links";

const EMPTY_DRAFT: SyllabusExtraction = { days: [], start_time: null, end_time: null, term_start: null, term_end: null, no_class_dates: [], items: [] };

export function CoursesScreen() {
  const { db, version } = useApp();
  const [courses, setCourses] = useState<Course[]>([]);
  const [selected, setSelected] = useState<number | null>(null);
  useEffect(() => {
    void listCourses(db).then((cs) => {
      setCourses(cs);
      setSelected((s) => s ?? cs[0]?.id ?? null);
    });
  }, [db, version]);

  if (!courses.length) return <div className="notice">No courses yet — connect Canvas in Setup and press Sync now.</div>;
  return (
    <div className="courses">
      <aside>
        {courses.map((c) => (
          <button key={c.id} className={c.id === selected ? "active" : ""} onClick={() => setSelected(c.id)}>
            <b>{c.code}</b>
            <span>{c.name}</span>
          </button>
        ))}
      </aside>
      {selected != null && <CourseDetail key={selected} course={courses.find((c) => c.id === selected)!} />}
    </div>
  );
}

function CourseDetail({ course }: { course: Course }) {
  const { db, cfg, version, run, toast } = useApp();
  const [meetings, setMeetings] = useState<Meeting[]>([]);
  const [pattern, setPattern] = useState<MeetingPattern | null>(null);
  const [tasks, setTasks] = useState<Task[]>([]);
  const [materialCount, setMaterialCount] = useState(0);
  const [draft, setDraft] = useState<{ x: SyllabusExtraction; dup: Set<number> } | null>(null);
  const [showAll, setShowAll] = useState(false);

  useEffect(() => {
    (async () => {
      const [ms, p, ts, mats] = await Promise.all([
        listMeetings(db, course.id), getPattern(db, course.id),
        listTasks(db, `course_id = $1 AND status = 'open'`, [course.id]), listMaterials(db, course.id),
      ]);
      setMeetings(ms); setPattern(p); setTasks(ts); setMaterialCount(mats.length);
    })();
  }, [db, course.id, version]);

  const openReview = async (x: SyllabusExtraction) => {
    const canvasTasks = await listTasks(db, `course_id = $1 AND source = 'canvas'`, [course.id]);
    setDraft({ x, dup: likelyDuplicates(x.items, canvasTasks) });
  };
  const readFromCanvas = () =>
    run("Reading syllabus…", async () => {
      const { text, source } = await syllabusTextFromCanvas(db, cfg, course.id);
      toast(`Read ${source}; asking the AI to extract dates…`);
      await openReview(await extractSyllabus(llmConfig(cfg), `${course.code} ${course.name}`, text));
    });
  const readFromFile = (file: File) =>
    run("Reading PDF…", async () => {
      const text = await pdfToText(await file.arrayBuffer());
      await openReview(await extractSyllabus(llmConfig(cfg), `${course.code} ${course.name}`, text));
    });
  const saveReview = (p: MeetingPattern | null, items: SyllabusItem[]) =>
    run("Saving & planning…", async () => {
      const r = await saveSyllabusReview(db, cfg, p, course.id, items);
      setDraft(null);
      toast(`Saved ${r.meetings} lectures and ${r.tasks} items. ${describeChange(r.change)}`);
    });
  const missed = (m: Meeting) =>
    run("Finding slides & planning…", async () => {
      const r = await missedAndPlan(db, cfg, m.id);
      toast(`${r.courseCode} lecture ${r.lectureNumber} marked missed. ${r.slidesFound ? `${r.slidesFound} slide file(s) found.` : "No slides found — linked course files."} Catch-up block added. ${describeChange(r.change)}`);
    });
  const unmiss = (m: Meeting) => run("Updating…", async () => toast(describeChange(await unmissAndPlan(db, cfg, m.id))));
  const setEstimate = (t: Task, minutes: number) =>
    run("Re-planning…", async () => {
      await setTaskEstimate(db, t.id, minutes, "user");
      await afterChange(db, cfg);
    });
  const setStatus = (t: Task, s: Task["status"]) =>
    run("Re-planning…", async () => {
      await setTaskStatus(db, t.id, s);
      await afterChange(db, cfg);
    });

  const now = new Date();
  const summary = attendanceSummary(meetings, now);
  const past = meetings.filter((m) => new Date(m.start_at) <= now).reverse();
  const next = meetings.filter((m) => new Date(m.start_at) > now).slice(0, 3);
  const shownPast = showAll ? past : past.slice(0, 8);

  if (draft)
    return <SyllabusReview courseId={course.id} draft={draft.x} duplicates={draft.dup} onSave={saveReview} onCancel={() => setDraft(null)} />;

  return (
    <div className="detail">
      <div className="toolbar">
        <h2>{course.code} <span className="hint">{course.name}</span></h2>
        <span className="spacer" />
        {course.html_url && <ExtLink url={course.html_url}>Open in Canvas</ExtLink>}
      </div>

      <section className="card">
        <h3>Syllabus & class schedule</h3>
        {pattern ? (
          <p>
            Lectures {pattern.days.map((d) => WEEKDAYS[d]).join("/")} {pattern.start_time}–{pattern.end_time}, {pattern.term_start} → {pattern.term_end} · {meetings.length} lectures
          </p>
        ) : (
          <p className="hint">No class schedule yet. Read the syllabus so the app knows your lectures (needed for attendance & slides).</p>
        )}
        <div className="row wrap">
          <button className="primary" onClick={readFromCanvas}>Read syllabus from Canvas</button>
          <label className="button">
            Upload syllabus PDF
            <input type="file" accept="application/pdf" hidden onChange={(e) => { const f = e.target.files?.[0]; if (f) void readFromFile(f); e.target.value = ""; }} />
          </label>
          <button onClick={() => void openReview(pattern ? { ...EMPTY_DRAFT, days: pattern.days, start_time: pattern.start_time, end_time: pattern.end_time, term_start: pattern.term_start, term_end: pattern.term_end, no_class_dates: pattern.no_class_dates } : EMPTY_DRAFT)}>
            {pattern ? "Edit schedule" : "Enter schedule manually"}
          </button>
        </div>
        <p className="hint">{materialCount} files/links synced from Canvas (used to find lecture slides).</p>
      </section>

      {meetings.length > 0 && (
        <section className="card">
          <h3>Attendance <span className="pill">{summary.attended}/{summary.held} attended</span> {summary.missed > 0 && <span className="pill warn">{summary.missed} missed</span>}</h3>
          <p className="hint">Past classes count as attended. Mark the ones you missed — you'll get a catch-up block with that lecture's slides.</p>
          <table className="list">
            <tbody>
              {next.map((m) => (
                <tr key={m.id} className="muted"><td>Lecture {m.lecture_number}</td><td>{fmtDateTime(m.start_at)}</td><td>upcoming</td><td /></tr>
              ))}
              {shownPast.map((m) => (
                <tr key={m.id} className={m.status === "missed" ? "missed" : ""}>
                  <td>Lecture {m.lecture_number}</td>
                  <td>{fmtDateTime(m.start_at)}</td>
                  <td>{m.status === "missed" ? "missed" : "attended"}</td>
                  <td>{m.status === "missed" ? <button className="small" onClick={() => unmiss(m)}>Undo</button> : <button className="small" onClick={() => missed(m)}>I missed this</button>}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {past.length > 8 && <button className="small" onClick={() => setShowAll(!showAll)}>{showAll ? "Show fewer" : `Show all ${past.length}`}</button>}
        </section>
      )}

      <section className="card">
        <h3>Open tasks</h3>
        <table className="list">
          <thead><tr><th>Due</th><th>Task</th><th>Est. minutes</th><th></th></tr></thead>
          <tbody>
            {tasks.map((t) => (
              <tr key={t.id}>
                <td>{t.due_at ? fmtDateTime(t.due_at) : "no date"}</td>
                <td>{t.title} <span className="hint">({t.source}{t.est_source === "llm" ? ", AI estimate" : ""})</span><LinkList links={t.links} max={2} /></td>
                <td><EstimateInput value={t.est_minutes} onCommit={(m) => setEstimate(t, m)} /></td>
                <td className="nowrap">
                  <button className="small" onClick={() => setStatus(t, "done")}>Done</button>
                  <button className="small danger" onClick={() => setStatus(t, "dropped")}>Drop</button>
                </td>
              </tr>
            ))}
            {!tasks.length && <tr><td colSpan={4} className="hint">No open tasks.</td></tr>}
          </tbody>
        </table>
      </section>
    </div>
  );
}

function EstimateInput({ value, onCommit }: { value: number | null; onCommit: (m: number) => void }) {
  const [v, setV] = useState(String(value ?? ""));
  useEffect(() => setV(String(value ?? "")), [value]);
  const commit = () => {
    const n = Math.round(Number(v));
    if (n > 0 && n !== value) onCommit(n);
  };
  return <input className="est" type="number" min={5} step={5} value={v} onChange={(e) => setV(e.target.value)} onBlur={commit} onKeyDown={(e) => e.key === "Enter" && commit()} />;
}
