//! What a sync reads from the database and writes into it. Every function here is one step.
use std::collections::{BTreeMap, BTreeSet};

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use rules::canvas::summarize_run::{Change, summarize_run};
use rules::canvas::sync_timing::{PartFacts, Trouble, is_part_due};
use rules::ids::Id;
use rules::sources::compare_records::ChangeKind;
use rules::sources::records::RecordKind;
use serde::Deserialize;
use serde_json::{Value, json};

use super::canvas_source::{CourseState, ReadResult};
use super::client::CanvasList;
use super::connect::{Connection, find_connection};
use super::courses::save_courses;
use super::map_records::CourseInput;
use crate::core::activity::{Activity, Actor, record_activity};
use crate::core::errors::{ErrorCode, Result};
use crate::core::owner_db::{Json, OwnerDb, make_id};
use crate::sources::import_records::{Batch, import_records};

/// The newest answer for each kind of each course. One from the future is left out here and below: the clock was wrong
/// then, and until that day comes, it would be the newest.
pub(super) const LAST_PARTS: &str = "SELECT part.course_id, part.kind, part.outcome,
        part.outcome = 'blocked' OR part.kind = 'file' AND part.is_list_closed AS is_daily,
        max(run.started_at) AS read_at
    FROM sync_part AS part
    JOIN sync_run AS run ON run.owner_id = part.owner_id AND run.id = part.run_id
    WHERE part.owner_id = :owner_id AND run.started_at <= :now GROUP BY part.course_id, part.kind";
/// The same with `good_at`, when it was last read. That can be before the newest answer.
pub(super) fn select_good_parts() -> String {
    format!(
        "SELECT last.course_id, last.kind, last.outcome, last.is_daily,
            (SELECT max(finished_at) FROM sync_part AS part
             WHERE part.owner_id = :owner_id AND part.course_id = last.course_id AND part.kind = last.kind
               AND part.outcome = 'ok' AND part.finished_at <= :now) AS good_at
         FROM ({LAST_PARTS}) AS last"
    )
}

/// Each `ChangeRow`. More conditions and the order come after it.
pub(super) const CHANGES: &str =
    "SELECT record.course_id, course.short_name, course.time_zone, record.title,
        record.kind, it.change, it.field, it.old_value, it.new_value, it.seen_at, it.run_id
    FROM record_change AS it
    JOIN source_record AS record ON record.owner_id = it.owner_id AND record.id = it.record_id
    JOIN course ON course.owner_id = it.owner_id AND course.id = record.course_id
    WHERE it.owner_id = :owner_id";
/// The courses that a sync reads. Those of another source, like a calendar link, aren't in Canvas.
pub(super) const IS_READ: &str =
    "course.is_followed = 1 AND course.is_closed = 0 AND course.removed_at IS NULL
        AND course.source_id IN (SELECT source_id FROM connection WHERE owner_id = :owner_id)";
/// What a course was asked longer ago is asked again anyway. Only the last good answer stays: it says how old the data is.
const KEEPS_PARTS_FOR: SignedDuration = SignedDuration::from_hours(7 * 24);

/// One kind of one course that the student follows.
#[derive(Clone)]
pub(super) struct Part {
    pub(super) course_id: Id,
    pub(super) external_id: String,
    pub(super) short_name: String,
    pub(super) first_seen_at: Timestamp,
    pub(super) kind: RecordKind,
    pub(super) is_due: bool,
}

#[derive(Deserialize)]
struct FollowedCourse {
    id: Id,
    external_id: String,
    short_name: String,
    first_seen_at: Timestamp,
    next_due_at: Option<Timestamp>,
}

#[derive(Deserialize)]
struct LastPart {
    course_id: Id,
    kind: RecordKind,
    is_daily: bool,
    read_at: Timestamp,
}

/// The course with the nearest deadline comes first. One that the school has closed is left out until it opens again.
pub(super) fn list_parts(
    db: &OwnerDb,
    now: Timestamp,
    is_fresh_start: bool,
    sync_minutes: u32,
) -> Result<Vec<Part>> {
    let courses: Vec<FollowedCourse> = db.all(
        &format!(
            "SELECT id, external_id, short_name, first_seen_at,
            (SELECT min(due_at) FROM source_record AS record
             WHERE record.owner_id = course.owner_id AND record.course_id = course.id
               AND record.removed_at IS NULL AND record.due_at >= :now) AS next_due_at
         FROM course WHERE owner_id = :owner_id
           AND {IS_READ}
         ORDER BY next_due_at IS NULL, next_due_at, external_id"
        ),
        json!({ "now": now }),
    )?;
    let sql = format!("SELECT course_id, kind, is_daily, read_at FROM ({LAST_PARTS})");
    let last: Vec<LastPart> = db.all(&sql, json!({ "now": now }))?;
    let last: BTreeMap<_, _> = last
        .iter()
        .map(|part| ((&part.course_id, part.kind), part))
        .collect();
    let parts = courses.iter().flat_map(|course| {
        RecordKind::ALL.map(|kind| {
            let last = last.get(&(&course.id, kind));
            let facts = PartFacts {
                last_read_at: last.map(|part| part.read_at),
                is_daily: last.is_some_and(|part| part.is_daily),
                next_due_at: course.next_due_at,
            };
            Part {
                course_id: course.id.clone(),
                external_id: course.external_id.clone(),
                short_name: course.short_name.clone(),
                first_seen_at: course.first_seen_at,
                kind,
                is_due: is_part_due(facts, is_fresh_start, sync_minutes, now),
            }
        })
    });
    Ok(parts.collect())
}

/// When the last run began, and what is in the way of the next one.
pub(super) fn find_trouble(db: &OwnerDb, now: Timestamp) -> Result<(Option<Timestamp>, Trouble)> {
    let sql = "SELECT max(started_at), min(CASE WHEN started_at > coalesce(
            (SELECT max(started_at) FROM sync_run
             WHERE owner_id = :owner_id AND started_at <= :now AND outcome IN ('ok', 'partial')), '')
             THEN started_at END)
        FROM sync_run WHERE owner_id = :owner_id AND started_at <= :now";
    let (last_run_at, failing_since): (Option<Timestamp>, Option<Timestamp>) =
        db.get(sql, json!({ "now": now }))?.unwrap_or_default();
    let trouble = match (failing_since, find_connection(db)?.last_problem) {
        (None, None) => Trouble::None,
        (_, problem) if needs_student(problem) => Trouble::NeedsStudent,
        // Without a run that failed, it was the student's look at the list of courses that found it out.
        (since, _) => Trouble::Passing {
            since: since.or(last_run_at).unwrap_or(now),
        },
    };
    Ok((last_run_at, trouble))
}

/// The app doesn't try again by itself.
pub(super) fn needs_student(problem: Option<ErrorCode>) -> bool {
    use ErrorCode::{Blocked, BlockedBySchool, DifferentCanvasUser, LoginRefused};
    matches!(
        problem,
        Some(LoginRefused | Blocked | BlockedBySchool | DifferentCanvasUser)
    )
}

pub(super) struct Run {
    pub(super) id: Id,
    pub(super) source_id: Id,
    pub(super) canvas_user_id: String,
}

/// Only one runs at a time, so any other that still says so was cut off.
pub(super) fn start_run(db: &OwnerDb, connection: Connection, now: Timestamp) -> Result<Run> {
    let sql = "SELECT id FROM sync_run WHERE owner_id = :owner_id AND outcome = 'running'";
    for (dead,) in db.all::<(Id,)>(sql, json!({}))? {
        finish_run(
            db,
            &dead,
            "failed",
            Some("The app ended in the middle."),
            now,
        )?;
    }
    let run = Run {
        id: make_id(),
        source_id: connection.source_id,
        canvas_user_id: connection.canvas_user_id,
    };
    db.run(
        "INSERT INTO sync_run (owner_id, id, source_id, started_at, outcome)
         VALUES (:owner_id, :id, :source, :now, 'running')",
        json!({ "id": run.id, "source": run.source_id, "now": now }),
    )?;
    Ok(run)
}

#[derive(Deserialize)]
pub(super) struct ChangeRow {
    course_id: Id,
    short_name: String,
    time_zone: Option<String>,
    pub(super) title: String,
    kind: RecordKind,
    pub(super) change: ChangeKind,
    pub(super) seen_at: Timestamp,
    pub(super) run_id: Option<Id>,
    field: Option<String>,
    old_value: Option<Json<Value>>,
    new_value: Option<Json<Value>>,
}

/// The entries for the student come from the stored changes, so that nothing is lost with a run that was cut off.
pub(super) fn finish_run(
    db: &OwnerDb,
    run_id: &Id,
    outcome: &str,
    problem: Option<&str>,
    now: Timestamp,
) -> Result<()> {
    db.transaction(|| {
        db.run(
            "UPDATE sync_run SET outcome = :outcome, problem = :problem, finished_at = :now
             WHERE owner_id = :owner_id AND id = :id",
            json!({ "id": run_id, "outcome": outcome, "problem": problem, "now": now }),
        )?;
        let sql = format!(
            "{CHANGES} AND it.run_id = :id
             ORDER BY course.short_name, course.id, record.due_at, record.title, it.field"
        );
        let rows: Vec<ChangeRow> = db.all(&sql, json!({ "id": run_id }))?;
        let is_same_course = |one: &ChangeRow, next: &ChangeRow| one.course_id == next.course_id;
        for rows in rows.chunk_by(is_same_course) {
            let course = &rows[0];
            let changes: Vec<_> = rows.iter().map(read_change).collect();
            let zone = read_zone(course.time_zone.as_deref());
            if let Some(summary) = summarize_run(&course.short_name, &changes, &zone) {
                record_news(db, summary, now)?;
            }
        }
        let sql =
            "DELETE FROM sync_part AS old WHERE owner_id = :owner_id AND finished_at < :before
            AND (outcome = 'failed' OR EXISTS (SELECT 1 FROM sync_part AS newer
                WHERE newer.owner_id = old.owner_id AND newer.course_id = old.course_id
                  AND newer.kind = old.kind AND newer.outcome <> 'failed'
                  AND newer.finished_at > old.finished_at))";
        db.run(sql, json!({ "before": now - KEEPS_PARTS_FOR }))
            .map(drop)
    })
}

pub(super) fn read_change(row: &ChangeRow) -> Change {
    let read = |value: &Option<Json<Value>>| value.as_ref().map(|value| value.0.clone());
    Change {
        title: row.title.clone(),
        kind: row.kind,
        change: row.change,
        field: row.field.clone(),
        old: read(&row.old_value),
        new: read(&row.new_value),
    }
}

/// Until the source has said it, that of this PC.
pub(super) fn read_zone(name: Option<&str>) -> TimeZone {
    let zone = name.and_then(|name| TimeZone::get(name).ok());
    zone.unwrap_or_else(TimeZone::system)
}

pub(super) fn record_news(db: &OwnerDb, summary: String, now: Timestamp) -> Result<()> {
    let activity = Activity {
        actor: Actor::App,
        area: "canvas",
        kind: "canvas_synced",
        summary,
        reason: "Canvas changed".to_owned(),
        undo: None,
    };
    record_activity(db, activity, now).map(drop)
}

#[derive(Deserialize)]
struct KnownCourse {
    id: Id,
    external_id: String,
    short_name: String,
    is_followed: Option<bool>,
    is_past: bool,
    is_removed: bool,
}

fn list_known(db: &OwnerDb) -> Result<Vec<KnownCourse>> {
    let sql = "SELECT id, external_id, short_name, is_followed, is_past,
            removed_at IS NOT NULL AS is_removed
        FROM course WHERE owner_id = :owner_id AND source_id = :source";
    db.all(sql, json!({ "source": find_connection(db)?.source_id }))
}

/// Only for these the list of the completed courses is needed.
fn is_missing(course: &KnownCourse, listed: &[CourseInput]) -> bool {
    (course.is_followed == Some(true) || !course.is_past && !course.is_removed)
        && !listed.iter().any(|it| it.external_id == course.external_id)
}

pub(super) fn has_missing_course(db: &OwnerDb, active: &[CourseInput]) -> Result<bool> {
    let mut known = list_known(db)?.into_iter();
    Ok(known.any(|course| is_missing(&course, active)))
}

/// New courses are only offered. One counts as removed if it is in neither of two whole lists. Its data stays, and so
/// does what the student has chosen, because it can come back.
pub(super) fn save_lists(
    db: &OwnerDb,
    active: CanvasList<CourseInput>,
    completed: Option<CanvasList<CourseInput>>,
    now: Timestamp,
) -> Result<()> {
    let known = list_known(db)?;
    let mut missing: Vec<_> = known
        .iter()
        .filter(|course| is_missing(course, &active.items))
        .collect();
    let mut are_whole = active.is_complete();
    let listed: BTreeSet<_> = active
        .items
        .iter()
        .map(|it| it.external_id.clone())
        .collect();
    save_courses(db, active.items, CourseState::Active, now)?;
    if let Some(mut completed) = completed {
        are_whole &= completed.is_complete();
        missing.retain(|course| is_missing(course, &completed.items));
        // Years of old courses are only offered when the student asks for them. One that is in both lists isn't old.
        let known: BTreeSet<_> = known.iter().map(|course| &course.external_id).collect();
        completed
            .items
            .retain(|it| known.contains(&it.external_id) && !listed.contains(&it.external_id));
        save_courses(db, completed.items, CourseState::Completed, now)?;
    } else {
        are_whole = false;
    }
    if !are_whole {
        return Ok(());
    }
    for course in missing.iter().filter(|course| !course.is_removed) {
        let sql = "UPDATE course SET removed_at = :now WHERE owner_id = :owner_id AND id = :id";
        db.run(sql, json!({ "id": course.id, "now": now }))?;
        if course.is_followed == Some(true) {
            let name = &course.short_name;
            record_news(
                db,
                format!("{name} is no longer in Canvas. What was read stays"),
                now,
            )?;
        }
    }
    Ok(())
}

/// `None`: the student doesn't follow the course any more, so nothing was stored. Else whether it was read.
pub(super) fn save_part(
    db: &OwnerDb,
    run_id: &Id,
    source_id: &Id,
    part: &Part,
    result: ReadResult,
    now: Timestamp,
) -> Result<Option<bool>> {
    let sql = "SELECT 1 FROM course WHERE owner_id = :owner_id AND id = :id AND is_followed = 1";
    if db
        .get::<(u8,)>(sql, json!({ "id": part.course_id }))?
        .is_none()
    {
        return Ok(None);
    }
    let save_outcome = |outcome: &str, problem: Option<&str>, is_list_closed: bool| {
        db.run(
            "INSERT INTO sync_part
               (owner_id, run_id, course_id, kind, outcome, problem, is_list_closed, finished_at)
             VALUES (:owner_id, :run, :course, :kind, :outcome, :problem, :is_list_closed, :now)",
            json!({
                "run": run_id,
                "course": part.course_id,
                "kind": part.kind,
                "outcome": outcome,
                "problem": problem,
                "is_list_closed": is_list_closed,
                "now": now,
            }),
        )
    };
    let error = match result {
        ReadResult::Blocked => {
            save_outcome("blocked", None, false)?;
            return Ok(Some(true));
        }
        ReadResult::Ok(found) => {
            let is_list_closed = found.is_list_closed;
            let batch = Batch {
                source_id: source_id.clone(),
                course_id: Some(part.course_id.clone()),
                kind: part.kind,
                records: found.records,
                is_complete: found.is_complete,
                run_id: Some(run_id.clone()),
            };
            let stored = db.transaction(|| {
                import_records(db, batch, now)?;
                save_outcome("ok", None, is_list_closed)
            });
            match stored {
                Ok(_) => return Ok(Some(true)),
                // No fault of Canvas, and the next list would fail too.
                Err(error) if error.is_disk_full() => return Err(error),
                // One list that can't be stored doesn't keep the others out.
                Err(error) => error,
            }
        }
        ReadResult::Failed(error) => error,
    };
    tracing::warn!(kind = ?part.kind, code = ?error.code, cause = error.describe_cause(), "a page of Canvas was not read");
    save_outcome("failed", Some(&error.message), false)?;
    Ok(Some(false))
}
