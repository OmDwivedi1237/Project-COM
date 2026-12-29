//! The student's courses, and which ones the app follows. What Canvas says never changes what the student has chosen.
use jiff::Timestamp;
use rules::canvas::suggest_courses::{CourseFacts, suggest_course};
use rules::ids::Id;
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::canvas_source::CourseState;
use super::connect::find_connection;
use super::map_records::CourseInput;
use super::sync_store::record_news;
use crate::app::Engine;
use crate::core::activity::{Activity, Actor, record_activity};
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::owner_db::{OwnerDb, make_id};
use crate::core::registry::Registry;

const LONGEST_SHORT_NAME: usize = 40;
const FOLLOWED: &str = "course_followed";
const RENAMED: &str = "course_renamed";

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Course {
    id: Id,
    name: String,
    short_name: String,
    /// 1 to 8, the course colors of the design.
    color: u8,
    term_name: Option<String>,
    /// What the student has chosen, or else what the app suggests.
    is_ticked: bool,
    /// `false`: the tick is only a suggestion.
    is_chosen: bool,
    /// Shown only when the student asks for it.
    is_older: bool,
    /// Why the app suggests it or not.
    reason: String,
}

#[derive(Deserialize)]
struct CourseRow {
    id: Id,
    name: String,
    short_name: String,
    color: u8,
    term_name: Option<String>,
    term_starts_at: Option<Timestamp>,
    term_ends_at: Option<Timestamp>,
    time_zone: Option<String>,
    is_followed: Option<bool>,
    is_student: Option<bool>,
    is_closed: bool,
    is_past: bool,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct CourseChoice {
    id: Id,
    is_followed: bool,
    short_name: String,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct CoursesRead {
    /// Canvas lists them, but doesn't say what they are. Usually the school hasn't opened them yet.
    unreadable: usize,
}

pub fn list_courses(db: &OwnerDb, now: Timestamp) -> Result<Vec<Course>> {
    let rows: Vec<CourseRow> = db.all(
        "SELECT id, name, short_name, color, term_name, term_starts_at, term_ends_at, time_zone,
                is_followed, is_student, is_closed, is_past
         FROM course WHERE owner_id = :owner_id AND removed_at IS NULL
         ORDER BY term_ends_at DESC, name COLLATE NOCASE, external_id",
        json!({}),
    )?;
    let courses = rows.into_iter().map(|row| {
        let facts = CourseFacts {
            is_closed: row.is_closed,
            is_past: row.is_past,
            is_student: row.is_student,
            term_starts_at: row.term_starts_at,
            term_ends_at: row.term_ends_at,
            time_zone: row.time_zone,
        };
        let suggestion = suggest_course(&facts, now);
        let course = Course {
            id: row.id,
            name: row.name,
            short_name: row.short_name,
            color: row.color,
            term_name: row.term_name,
            is_ticked: row.is_followed.unwrap_or(suggestion.is_suggested),
            is_chosen: row.is_followed.is_some(),
            is_older: suggestion.is_older && row.is_followed != Some(true),
            reason: suggestion.reason,
        };
        (suggestion.is_suggested, course)
    });
    let mut courses: Vec<_> = courses.collect();
    // By the suggestion and not by the choice, so that no row jumps away when it is saved.
    courses.sort_by_key(|(is_suggested, _)| !is_suggested);
    Ok(courses.into_iter().map(|(_, course)| course).collect())
}

impl Engine {
    /// Asks Canvas, and keeps what it says.
    pub async fn read_courses(&self, owner: &Id, state: CourseState) -> Result<CoursesRead> {
        let source = self.open_canvas(owner).await?;
        let is_replaced = || {
            let words = "The login was replaced in the meantime. Try again.";
            AppError::new(ErrorCode::Conflict, words)
        };
        let list = source.list_courses(state).await;
        let list = self.keep_answer(owner, &source, list).await?;
        let list = list.ok_or_else(is_replaced)?;
        let now = self.now();
        let save = move |db: &OwnerDb| {
            let mut items = list.items;
            if matches!(state, CourseState::Completed) {
                // One that the list of now has too isn't old. If it has just ended, the next sync finds that out.
                let sql = "SELECT external_id FROM course WHERE owner_id = :owner_id
                    AND source_id = :source AND is_past = 0 AND removed_at IS NULL";
                let source_id = find_connection(db)?.source_id;
                let current: Vec<(String,)> = db.all(sql, json!({ "source": source_id }))?;
                items.retain(|it| !current.iter().any(|(id,)| *id == it.external_id));
            }
            let unnamed = db.transaction(|| save_courses(db, items, state, now))?;
            Ok(CoursesRead {
                unreadable: unnamed + list.skipped,
            })
        };
        let read = self.with_db_of(owner, &source, save).await?;
        read.ok_or_else(is_replaced)
    }
}

/// Gives back how many have no name, neither now nor from before.
pub(super) fn save_courses(
    db: &OwnerDb,
    courses: Vec<CourseInput>,
    state: CourseState,
    now: Timestamp,
) -> Result<usize> {
    let source_id = find_connection(db)?.source_id;
    let is_past = matches!(state, CourseState::Completed);
    let sql = "SELECT id, short_name FROM course WHERE owner_id = :owner_id AND source_id = :source
        AND is_followed = 1 AND removed_at IS NOT NULL";
    let gone: Vec<(Id, String)> = db.all(sql, json!({ "source": source_id }))?;
    let mut unnamed = 0;
    for course in courses {
        if course.is_closed {
            let sql = "UPDATE course SET is_closed = 1, removed_at = NULL
                WHERE owner_id = :owner_id AND source_id = :source AND external_id = :external";
            let params = json!({ "source": source_id, "external": course.external_id });
            if db.run(sql, params)? > 0 {
                continue;
            }
        }
        let names = [&course.name, &course.code];
        let mut names = names
            .into_iter()
            .flatten()
            .filter(|it| !it.trim().is_empty());
        let Some(name) = names.next() else {
            unnamed += 1;
            continue;
        };
        let short_name = names.next().unwrap_or(name).trim();
        let short_name: String = short_name.chars().take(LONGEST_SHORT_NAME).collect();
        db.run(
            "INSERT INTO course
               (owner_id, id, source_id, external_id, name, short_name, color, term_name,
                term_starts_at, term_ends_at, time_zone, is_student, is_closed, is_past, first_seen_at)
             VALUES (:owner_id, :id, :source, :external, :name, :short_name, :color, :term_name,
                :term_starts_at, :term_ends_at, :time_zone, :is_student, :is_closed, :is_past, :now)
             ON CONFLICT (owner_id, source_id, external_id) DO UPDATE SET
                name = excluded.name, term_name = excluded.term_name,
                term_starts_at = excluded.term_starts_at, term_ends_at = excluded.term_ends_at,
                time_zone = excluded.time_zone, is_student = excluded.is_student,
                is_closed = excluded.is_closed, is_past = excluded.is_past, removed_at = NULL",
            json!({
                "id": make_id(),
                "source": source_id,
                "external": course.external_id,
                "name": name.trim(),
                "short_name": short_name.trim_end(),
                "color": choose_color(db, now)?,
                "term_name": course.term_name,
                "term_starts_at": course.term_starts_at,
                "term_ends_at": course.term_ends_at,
                "time_zone": course.time_zone,
                "is_student": course.is_student,
                "is_closed": course.is_closed,
                "is_past": is_past,
                "now": now,
            }),
        )?;
    }
    for (id, name) in gone {
        let sql =
            "SELECT 1 FROM course WHERE owner_id = :owner_id AND id = :id AND removed_at IS NULL";
        if db.get::<(u8,)>(sql, json!({ "id": id }))?.is_some() {
            record_news(db, format!("{name} is back in Canvas"), now)?;
        }
    }
    Ok(unnamed)
}

/// The one that the fewest courses of now have, so eight courses in a row get eight colors.
fn choose_color(db: &OwnerDb, now: Timestamp) -> Result<u8> {
    let sql = "SELECT color FROM course WHERE owner_id = :owner_id AND removed_at IS NULL
        AND (is_followed = 1 OR is_past = 0 AND coalesce(term_ends_at > :now, 1))";
    let used: Vec<u8> = db.all(sql, json!({ "now": now }))?;
    let count = |color: &u8| used.iter().filter(|it| *it == color).count();
    Ok((1..=8).min_by_key(count).unwrap_or(1))
}

/// All of them, or none.
pub fn choose_courses(db: &OwnerDb, choices: Vec<CourseChoice>, now: Timestamp) -> Result<()> {
    db.transaction(|| {
        for choice in &choices {
            choose_course(db, choice, now)?;
        }
        Ok(())
    })
}

#[derive(Deserialize)]
struct Chosen {
    name: String,
    short_name: String,
    is_followed: Option<bool>,
}

fn choose_course(db: &OwnerDb, choice: &CourseChoice, now: Timestamp) -> Result<()> {
    let sql =
        "SELECT name, short_name, is_followed FROM course WHERE owner_id = :owner_id AND id = :id";
    let old: Option<Chosen> = db.get(sql, json!({ "id": choice.id }))?;
    let old = old
        .ok_or_else(|| AppError::new(ErrorCode::NotFound, "This course doesn't exist any more."))?;
    let short_name = choice.short_name.trim();
    if short_name.is_empty() || short_name.chars().count() > LONGEST_SHORT_NAME {
        let words = format!(
            "The short name of {} needs 1 to {LONGEST_SHORT_NAME} letters.",
            old.name
        );
        return Err(AppError::new(ErrorCode::BadRequest, &words));
    }
    let sql = "UPDATE course SET short_name = :short_name, is_followed = :is_followed
        WHERE owner_id = :owner_id AND id = :id";
    let is_followed = choice.is_followed;
    db.run(
        sql,
        json!({ "id": choice.id, "short_name": short_name, "is_followed": is_followed }),
    )?;
    if old.short_name != short_name {
        let undo = Renamed {
            course: choice.id.clone(),
            from: old.short_name.clone(),
            to: short_name.to_owned(),
        };
        let summary = format!("Renamed {} to {short_name}", old.short_name);
        record_choice(db, RENAMED, summary, json!(undo), now)?;
    }
    // Leaving a course out that was never followed changes nothing.
    if old.is_followed.unwrap_or(false) != is_followed {
        let undo = Followed {
            course: choice.id.clone(),
            from: old.is_followed,
            to: is_followed,
        };
        let summary = if is_followed {
            format!("Started following {short_name}")
        } else {
            format!("Stopped following {short_name}. What was read stays")
        };
        record_choice(db, FOLLOWED, summary, json!(undo), now)?;
    }
    Ok(())
}

fn record_choice(
    db: &OwnerDb,
    kind: &str,
    summary: String,
    undo: serde_json::Value,
    now: Timestamp,
) -> Result<()> {
    let activity = Activity {
        actor: Actor::User,
        area: "canvas",
        kind,
        summary,
        reason: "You chose it under Courses".to_owned(),
        undo: Some(undo),
    };
    record_activity(db, activity, now).map(drop)
}

#[derive(Serialize, Deserialize)]
struct Followed {
    course: Id,
    /// `None`: not chosen yet.
    from: Option<bool>,
    to: bool,
}

#[derive(Serialize, Deserialize)]
struct Renamed {
    course: Id,
    from: String,
    to: String,
}

pub fn register_undos(registry: &mut Registry) {
    registry.register_undo(FOLLOWED, |db, undo: Followed, _| {
        let sql = "UPDATE course SET is_followed = :from
            WHERE owner_id = :owner_id AND id = :course AND is_followed = :to";
        refuse_if_changed(db.run(sql, json!(undo))?)
    });
    registry.register_undo(RENAMED, |db, undo: Renamed, _| {
        let sql = "UPDATE course SET short_name = :from
            WHERE owner_id = :owner_id AND id = :course AND short_name = :to";
        refuse_if_changed(db.run(sql, json!(undo))?)
    });
}

fn refuse_if_changed(rows: usize) -> Result<()> {
    let words = "This course was changed again since. Change it under Courses.";
    match rows {
        0 => Err(AppError::new(ErrorCode::Conflict, words)),
        _ => Ok(()),
    }
}
