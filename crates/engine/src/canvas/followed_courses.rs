//! For the page "Courses": what the app has of each course that the student follows, and what has changed in it.
use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use rules::canvas::summarize_run::{describe_change, describe_many};
use rules::ids::Id;
use rules::sources::compare_records::ChangeKind;
use rules::sources::records::{FilePayload, RecordKind};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::connect::read_connection;
use super::files::check_may_be_stored;
use super::sync_store::{
    CHANGES, ChangeRow, needs_student, read_change, read_zone, select_good_parts,
};
use crate::core::errors::Result;
use crate::core::owner_db::{Json, OwnerDb};

/// The newest ones. All stay in the database.
// shortcut: older ones can't be seen here, until the page Activity can look through them.
const MOST_CHANGES: usize = 200;

#[derive(Serialize, TS)]
#[ts(export)]
pub struct FollowedCourse {
    id: Id,
    name: String,
    short_name: String,
    /// 1 to 8, the course colors of the design.
    color: u8,
    /// When the oldest of what is shown was read. `None`: not yet.
    read_at: Option<Timestamp>,
    /// "3 assignments, 2 modules". Empty if there is nothing.
    content: String,
    /// What can't be read now and why, in whole sentences.
    gaps: Vec<String>,
    /// The newest first.
    changes: Vec<CourseChange>,
    files: Vec<ListedFile>,
}

#[derive(Serialize, TS)]
#[ts(export)]
struct CourseChange {
    at: Timestamp,
    /// Of the item. `None`: many at once.
    title: Option<String>,
    words: String,
}

#[derive(Serialize, TS)]
#[ts(export)]
struct ListedFile {
    id: Id,
    name: String,
    /// `None`: there is nothing to open any more.
    web_url: Option<String>,
    can_be_saved: bool,
    is_removed: bool,
    /// Why it is only here, or only in Canvas.
    note: Option<String>,
}

#[derive(Deserialize)]
struct CourseRow {
    id: Id,
    name: String,
    short_name: String,
    color: u8,
    time_zone: Option<String>,
    is_closed: bool,
    is_removed: bool,
}

pub(super) fn list_followed(db: &OwnerDb, now: Timestamp) -> Result<Vec<FollowedCourse>> {
    let sql = "SELECT id, name, short_name, color, time_zone, is_closed, removed_at IS NOT NULL AS is_removed
        FROM course WHERE owner_id = :owner_id AND is_followed = 1
        ORDER BY short_name COLLATE NOCASE, external_id";
    let courses: Vec<CourseRow> = db.all(sql, json!({}))?;
    let parts = list_parts(db, now)?;
    let tries_again = read_connection(db)?.is_some_and(|it| !needs_student(it.last_problem));
    let describe = |course: CourseRow| {
        let parts: Vec<_> = parts
            .iter()
            .filter(|it| it.course_id == course.id)
            .collect();
        Ok(FollowedCourse {
            read_at: find_oldest(&parts),
            content: count_content(db, &course.id)?,
            gaps: describe_gaps(&course, &parts, tries_again),
            changes: list_changes(db, &course)?,
            files: list_files(db, &course.id)?,
            id: course.id,
            name: course.name,
            short_name: course.short_name,
            color: course.color,
        })
    };
    courses.into_iter().map(describe).collect()
}

/// The last answer for one kind of one course.
#[derive(Deserialize)]
struct PartRow {
    course_id: Id,
    kind: RecordKind,
    outcome: String,
    is_daily: bool,
    good_at: Option<Timestamp>,
}

fn list_parts(db: &OwnerDb, now: Timestamp) -> Result<Vec<PartRow>> {
    let sql = format!("{} ORDER BY last.kind", select_good_parts());
    db.all(&sql, json!({ "now": now }))
}

/// As in the line about all courses: what comes once a day counts only if there is nothing else, and so does what the
/// last try didn't get.
fn find_oldest(parts: &[&PartRow]) -> Option<Timestamp> {
    let oldest = |counts: fn(&PartRow) -> bool| {
        let parts = parts.iter().filter(|part| counts(part));
        parts.filter_map(|part| part.good_at).min()
    };
    oldest(|part| part.outcome == "ok" && !part.is_daily)
        .or_else(|| oldest(|part| !part.is_daily))
        .or_else(|| oldest(|_| true))
}

fn count_content(db: &OwnerDb, course_id: &Id) -> Result<String> {
    let sql = "SELECT kind, count(*) FROM source_record
        WHERE owner_id = :owner_id AND course_id = :course AND removed_at IS NULL GROUP BY kind";
    let counts: Vec<(RecordKind, u64)> = db.all(sql, json!({ "course": course_id }))?;
    let counts: BTreeMap<_, _> = counts.into_iter().collect();
    let kinds = RecordKind::ALL.iter();
    let words = kinds.filter_map(|kind| match counts.get(kind)? {
        1 => Some(format!("1 {}", kind.name().0)),
        count => Some(format!("{count} {}", kind.name().1)),
    });
    Ok(words.collect::<Vec<_>>().join(", "))
}

fn describe_gaps(course: &CourseRow, parts: &[&PartRow], tries_again: bool) -> Vec<String> {
    if course.is_removed {
        return vec!["This course is no longer in Canvas. What was read stays.".to_owned()];
    }
    if course.is_closed {
        return vec!["Your school has closed this course. What was read stays.".to_owned()];
    }
    let name = |outcome: &str| {
        let parts = parts.iter().filter(|part| part.outcome == outcome);
        let names: Vec<_> = parts.map(|part| part.kind.name().1).collect();
        names.join(", ")
    };
    let (blocked, failed) = (name("blocked"), name("failed"));
    let mut gaps = Vec::new();
    if !blocked.is_empty() {
        gaps.push(format!("Closed in Canvas for students: {blocked}."));
    }
    // `is_daily` for a good answer: its list is closed.
    if parts
        .iter()
        .any(|part| part.outcome == "ok" && part.is_daily)
    {
        gaps.push(
            "Its list of files is closed, so only files that the course links to are here."
                .to_owned(),
        );
    }
    if !failed.is_empty() {
        let hope = if tries_again {
            " The app tries again by itself."
        } else {
            ""
        };
        gaps.push(format!("Not read last time: {failed}.{hope}"));
    }
    // A first sync that was cut off. Without any part the page says that nothing was read.
    let mut never = RecordKind::ALL.to_vec();
    never.retain(|kind| parts.iter().all(|part| part.kind != *kind));
    if !parts.is_empty() && !never.is_empty() {
        let names: Vec<_> = never.iter().map(|kind| kind.name().1).collect();
        gaps.push(format!("Not read yet: {}.", names.join(", ")));
    }
    gaps
}

fn list_changes(db: &OwnerDb, course: &CourseRow) -> Result<Vec<CourseChange>> {
    let sql = format!(
        "{CHANGES} AND record.course_id = :course
         ORDER BY it.seen_at DESC, it.change = 'added', record.due_at, record.title, it.field"
    );
    let rows: Vec<ChangeRow> = db.all(&sql, json!({ "course": course.id }))?;
    let zone = read_zone(course.time_zone.as_deref());
    let mut added: BTreeMap<_, usize> = BTreeMap::new();
    for row in rows.iter().filter(|row| row.change == ChangeKind::Added) {
        *added.entry(&row.run_id).or_default() += 1;
    }
    let mut told = BTreeSet::new();
    let changes = rows.iter().filter_map(|row| {
        // The first sync brings everything. That is one line, as in the activity.
        let count = added.get(&row.run_id).copied().unwrap_or_default();
        let many =
            describe_many(ChangeKind::Added, count).filter(|_| row.change == ChangeKind::Added);
        let (title, words) = match many {
            Some(words) => (None, told.insert(&row.run_id).then_some(words)?),
            None => (
                Some(row.title.clone()),
                describe_change(&read_change(row), &zone)?,
            ),
        };
        Some(CourseChange {
            at: row.seen_at,
            title,
            words,
        })
    });
    Ok(changes.take(MOST_CHANGES).collect())
}

#[derive(Deserialize)]
struct FileRow {
    id: Id,
    title: String,
    web_url: Option<String>,
    payload: Json<FilePayload>,
    is_removed: bool,
}

fn list_files(db: &OwnerDb, course_id: &Id) -> Result<Vec<ListedFile>> {
    // Of one that is gone and was never stored, nothing is left to open.
    let sql = "SELECT id, title, web_url, payload, removed_at IS NOT NULL AS is_removed
        FROM source_record WHERE owner_id = :owner_id AND course_id = :course AND kind = 'file'
            AND (removed_at IS NULL OR stored_sha256 IS NOT NULL)
        ORDER BY title COLLATE NOCASE, external_id";
    let rows: Vec<FileRow> = db.all(sql, json!({ "course": course_id }))?;
    let files = rows.into_iter().map(|row| {
        let problem = check_may_be_stored(&row.payload.0).err();
        let note = match problem {
            _ if row.is_removed => Some("removed in Canvas".to_owned()),
            problem => problem.map(|error| error.message),
        };
        ListedFile {
            id: row.id,
            name: row.title,
            can_be_saved: row.is_removed || note.is_none(),
            is_removed: row.is_removed,
            web_url: row.web_url.filter(|_| !row.is_removed),
            note,
        }
    });
    Ok(files.collect())
}
