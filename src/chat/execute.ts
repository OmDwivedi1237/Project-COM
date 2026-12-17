import type { Db } from "../db/db";
import { getCourse, listCourses, listTasks } from "../db/repo";
import type { AppConfig } from "../lib/config";
import { afterChange, missedAndPlan } from "../app/actions";
import { addDays, fmtDateTime } from "../lib/time";
import { resolveMeeting, type ChatAction } from "./chat";

/** Run a chat tool action with the same code paths the buttons use; returns text to append to the reply. */
export async function executeChatAction(db: Db, cfg: AppConfig, action: ChatAction): Promise<string> {
  switch (action.type) {
    case "mark_missed": {
      const course = await getCourse(db, action.course_id);
      if (!course) return "⚠ I couldn't tell which course you meant — try the course code.";
      const meeting = await resolveMeeting(db, course.id, action.date);
      if (!meeting) return `⚠ No ${course.code} lecture found on or just before ${action.date}. Is its class schedule set up in Courses?`;
      if (meeting.status === "missed") return `${course.code} lecture ${meeting.lecture_number} (${meeting.date}) was already marked missed.`;
      const r = await missedAndPlan(db, cfg, meeting.id);
      const slides = r.task.links.map((l) => `• ${l.title}`).join("\n");
      return `✅ Marked ${course.code} lecture ${r.lectureNumber} (${meeting.date}) as missed. Catch-up due ${fmtDateTime(r.task.due_at!)}.\n${r.slidesFound ? `Slides:\n${slides}` : "No slides matched that lecture number — linked course files instead."}`;
    }
    case "list_due": {
      const now = new Date();
      const days = Math.max(1, Math.min(60, action.days || 7));
      const tasks = await listTasks(db, `status = 'open' AND due_at > $1 AND due_at < $2`, [now.toISOString(), addDays(now, days).toISOString()]);
      const codes = new Map((await listCourses(db)).map((c) => [c.id, c.code]));
      if (!tasks.length) return `Nothing due in the next ${days} days.`;
      return `Due in the next ${days} days:\n${tasks.map((t) => `• ${fmtDateTime(t.due_at!)} — ${t.course_id != null ? codes.get(t.course_id) + " " : ""}${t.title}`).join("\n")}`;
    }
    case "replan": {
      const c = await afterChange(db, cfg, new Date(), { full: true });
      return `🔄 Re-planned: ${c.replan.total} upcoming study blocks.${c.replan.unfit.length ? ` ${c.replan.unfit.length} task(s) don't fit before their deadline.` : ""}`;
    }
  }
}
