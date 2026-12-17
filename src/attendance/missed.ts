import type { Db } from "../db/db";
import { getCourse, getMeeting, getTask, listMaterials, listMeetings, setMeetingStatus, setTaskStatus, upsertTask } from "../db/repo";
import type { Task } from "../lib/types";
import { addMinutes, fmtDateTime } from "../lib/time";
import { findLectureMaterials, materialsToLinks } from "../slides/match";

export const catchupTaskId = (meetingId: string) => `catchup-${meetingId}`;

export interface MissedResult {
  task: Task;
  slidesFound: number;
  lectureNumber: number;
  courseCode: string;
}

/**
 * "I missed this lecture": mark it, find that lecture's numbered slides, and create a
 * catch-up task due before the next class. The caller re-plans afterwards.
 */
export async function markMissed(db: Db, meetingId: string, now = new Date()): Promise<MissedResult> {
  const meeting = await getMeeting(db, meetingId);
  if (!meeting) throw new Error(`Unknown class meeting ${meetingId}`);
  const course = await getCourse(db, meeting.course_id);
  const code = course?.code ?? `Course ${meeting.course_id}`;
  await setMeetingStatus(db, meetingId, "missed");

  const slides = findLectureMaterials(await listMaterials(db, meeting.course_id), meeting.lecture_number);
  const links = materialsToLinks(slides);
  if (!links.length && course?.html_url) links.push({ title: "Course files (slides not found)", url: `${course.html_url}/files` });

  // Due before the next class of this course; at least 6h from now so it can actually be scheduled.
  const after = new Date(Math.max(now.getTime(), new Date(meeting.end_at).getTime()));
  const next = (await listMeetings(db, meeting.course_id)).find((m) => new Date(m.start_at) > after);
  let due = next ? new Date(next.start_at) : addMinutes(now, 3 * 24 * 60);
  if (due.getTime() - now.getTime() < 6 * 3600_000) due = addMinutes(now, 24 * 60);

  const existing = await getTask(db, catchupTaskId(meetingId));
  const task: Task = {
    id: catchupTaskId(meetingId),
    course_id: meeting.course_id,
    source: "catchup",
    kind: "catchup",
    title: `Catch up: ${code} Lecture ${meeting.lecture_number}`,
    description: `Missed lecture ${meeting.lecture_number} on ${fmtDateTime(meeting.start_at)}. Review the slides and notes.`,
    due_at: due.toISOString(),
    points: null,
    html_url: links[0]?.url ?? null,
    est_minutes: existing?.est_minutes ?? 60,
    est_source: existing?.est_source ?? "default",
    status: "open",
    links,
    note: slides.length ? null : "Slides not found for this lecture number — check the course files.",
  };
  await upsertTask(db, task);
  return { task, slidesFound: slides.length, lectureNumber: meeting.lecture_number, courseCode: code };
}

/** Undo: back to unmarked, and drop the catch-up task. */
export async function unmarkMissed(db: Db, meetingId: string): Promise<void> {
  await setMeetingStatus(db, meetingId, "unmarked");
  if (await getTask(db, catchupTaskId(meetingId))) await setTaskStatus(db, catchupTaskId(meetingId), "dropped");
}
