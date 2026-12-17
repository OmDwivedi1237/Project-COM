import { useState } from "react";
import type { SyllabusExtraction, SyllabusItem } from "../syllabus/extract";
import { ITEM_TYPES } from "../syllabus/extract";
import type { MeetingPattern } from "../lib/types";
import { WEEKDAYS } from "../lib/time";

/**
 * The model's extraction is a draft. Nothing is saved until the student confirms it here,
 * because one wrong exam date ruins trust in the whole plan.
 */
export function SyllabusReview({
  courseId,
  draft,
  duplicates,
  onSave,
  onCancel,
}: {
  courseId: number;
  draft: SyllabusExtraction;
  duplicates: Set<number>;
  onSave: (pattern: MeetingPattern | null, items: SyllabusItem[]) => void;
  onCancel: () => void;
}) {
  const [days, setDays] = useState<number[]>(draft.days);
  const [start, setStart] = useState(draft.start_time ?? "");
  const [end, setEnd] = useState(draft.end_time ?? "");
  const [termStart, setTermStart] = useState(draft.term_start ?? "");
  const [termEnd, setTermEnd] = useState(draft.term_end ?? "");
  const [noClass, setNoClass] = useState(draft.no_class_dates.join(", "));
  const [items, setItems] = useState(draft.items.map((it, i) => ({ ...it, keep: !duplicates.has(i) })));

  const scheduleComplete = days.length > 0 && start && end && termStart && termEnd;
  const toggleDay = (d: number) => setDays((ds) => (ds.includes(d) ? ds.filter((x) => x !== d) : [...ds, d].sort()));
  const patchItem = (i: number, p: Partial<(typeof items)[number]>) => setItems((xs) => xs.map((x, j) => (j === i ? { ...x, ...p } : x)));

  const save = () => {
    const pattern: MeetingPattern | null = scheduleComplete
      ? {
          course_id: courseId, days, start_time: start, end_time: end, term_start: termStart, term_end: termEnd,
          no_class_dates: noClass.split(/[,\s]+/).map((s) => s.trim()).filter((s) => /^\d{4}-\d{2}-\d{2}$/.test(s)),
        }
      : null;
    onSave(pattern, items.filter((i) => i.keep && i.date && i.title).map(({ keep: _keep, ...rest }) => rest));
  };

  return (
    <div className="review card">
      <h3>Check what the AI read</h3>
      <p className="hint">Fix anything wrong. Lecture numbers come from this schedule, so slides line up with the right class.</p>
      <div className="row wrap">
        <span>Lecture days:</span>
        {[1, 2, 3, 4, 5, 6, 0].map((d) => (
          <label key={d} className="inline"><input type="checkbox" checked={days.includes(d)} onChange={() => toggleDay(d)} />{WEEKDAYS[d]}</label>
        ))}
      </div>
      <div className="grid4">
        <label>Starts<input type="time" value={start} onChange={(e) => setStart(e.target.value)} /></label>
        <label>Ends<input type="time" value={end} onChange={(e) => setEnd(e.target.value)} /></label>
        <label>First day of term<input type="date" value={termStart} onChange={(e) => setTermStart(e.target.value)} /></label>
        <label>Last day of term<input type="date" value={termEnd} onChange={(e) => setTermEnd(e.target.value)} /></label>
      </div>
      <label>No-class dates (YYYY-MM-DD, comma separated)<input value={noClass} onChange={(e) => setNoClass(e.target.value)} placeholder="2026-09-07, 2026-11-26" /></label>
      {!scheduleComplete && <p className="hint warn">Class schedule incomplete — attendance tracking for this course needs days, times and term dates.</p>}

      <h4>Dated items ({items.filter((i) => i.keep).length} selected)</h4>
      {duplicates.size > 0 && <p className="hint">Items that look like Canvas assignments on the same day are unchecked so they aren't counted twice.</p>}
      <table className="list">
        <thead><tr><th></th><th>Date</th><th>Type</th><th>Title</th></tr></thead>
        <tbody>
          {items.map((it, i) => (
            <tr key={i} className={it.keep ? "" : "muted"}>
              <td><input type="checkbox" checked={it.keep} onChange={(e) => patchItem(i, { keep: e.target.checked })} /></td>
              <td><input type="date" value={it.date} onChange={(e) => patchItem(i, { date: e.target.value })} /></td>
              <td>
                <select value={it.type} onChange={(e) => patchItem(i, { type: e.target.value as SyllabusItem["type"] })}>
                  {ITEM_TYPES.map((t) => <option key={t}>{t}</option>)}
                </select>
              </td>
              <td><input value={it.title} onChange={(e) => patchItem(i, { title: e.target.value })} /></td>
            </tr>
          ))}
          {!items.length && <tr><td colSpan={4} className="hint">No dated items found.</td></tr>}
        </tbody>
      </table>
      <button className="small" onClick={() => setItems((xs) => [...xs, { date: "", type: "exam", title: "", keep: true }])}>+ Add item</button>
      <div className="row">
        <button className="primary" onClick={save}>Save to my plan</button>
        <button onClick={onCancel}>Cancel</button>
      </div>
    </div>
  );
}
