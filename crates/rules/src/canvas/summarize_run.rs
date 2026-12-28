//! What one sync has changed in a course, in one entry that a person can read.
use std::collections::BTreeMap;

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;
use jiff::{Timestamp, Unit};
use serde_json::Value;

use crate::show_time::show_moment;
use crate::sources::compare_records::ChangeKind;
use crate::sources::records::RecordKind;

/// From here on the changes of one field become one line.
const MANY: usize = 5;

pub struct Change {
    pub title: String,
    pub kind: RecordKind,
    pub change: ChangeKind,
    /// Only for `Changed`, like the two values.
    pub field: Option<String>,
    pub old: Option<Value>,
    pub new: Option<Value>,
}

/// `None`: nothing that a student wants to hear of.
pub fn summarize_run(course: &str, changes: &[Change], zone: &TimeZone) -> Option<String> {
    let tell = |change: &Change| {
        let words = describe_change(change, zone)?;
        Some(format!("\"{}\": {words}", change.title))
    };
    let mut lines = Vec::new();
    for kind in [ChangeKind::Added, ChangeKind::Removed, ChangeKind::Returned] {
        let items: Vec<_> = changes.iter().filter(|it| it.change == kind).collect();
        match describe_many(kind, items.len()) {
            Some(words) => lines.push(words),
            None => lines.extend(items.into_iter().filter_map(tell)),
        }
    }
    let mut fields: BTreeMap<&str, (&str, Vec<&Change>)> = BTreeMap::new();
    for change in changes {
        let field = change.field.as_deref().unwrap_or_default();
        if let Some(name) = name_field(change.kind, field) {
            fields
                .entry(field)
                .or_insert((name, Vec::new()))
                .1
                .push(change);
        }
    }
    for (field, (name, changes)) in fields {
        if changes.len() < MANY {
            lines.extend(changes.into_iter().filter_map(tell));
        } else if is_date(field) {
            lines.extend(sum_up_dates(name, &changes, zone));
        } else {
            lines.push(format!("{} {name}s changed", changes.len()));
        }
    }
    (!lines.is_empty()).then(|| format!("{course}: {}", lines.join("; ")))
}

/// What happened to one item, in the words of the activity and of the list of changes. The name of the item isn't in it.
/// `None`: nothing that a student wants to hear of.
pub fn describe_change(change: &Change, zone: &TimeZone) -> Option<String> {
    if let Some(event) = name_event(change.change) {
        return Some(format!("{} {event}", change.kind.name().0));
    }
    let field = change.field.as_deref().unwrap_or_default();
    let name = name_field(change.kind, field)?;
    Some(describe_values(name, is_date(field), change, zone))
}

/// One line instead of one for each item. `None`: they are few enough to be named.
pub fn describe_many(kind: ChangeKind, count: usize) -> Option<String> {
    let event = name_event(kind).filter(|_| count >= MANY)?;
    Some(format!("{count} items {event}"))
}

/// `None`: the item stays where it is, and one of its fields is another.
fn name_event(change: ChangeKind) -> Option<&'static str> {
    match change {
        ChangeKind::Added => Some("added"),
        ChangeKind::Removed => Some("removed in Canvas"),
        ChangeKind::Returned => Some("back in Canvas"),
        ChangeKind::Changed => None,
    }
}

/// In the words of the student. `None` for what only says how Canvas keeps it, such as an address or a position.
fn name_field(kind: RecordKind, field: &str) -> Option<&'static str> {
    Some(match field {
        "due_at" => "due date",
        "opens_at" => "opening date",
        "closes_at" => "closing date",
        "starts_at" => "start",
        "ends_at" => "end",
        "starts_on" => "day",
        "title" => "name",
        "place" => "place",
        "points_possible" => "point value",
        "hand_in_types" => "hand-in type",
        "submission.state" => "hand-in state",
        "submission.score" => "score",
        "submission.is_late" => "late mark",
        "submission.is_missing" => "missing mark",
        "description_html" | "body_html" => "text",
        "items" => "content",
        // The text of a page or an announcement says it better.
        "updated_at" if kind == RecordKind::File => "version",
        _ => return None,
    })
}

/// "version" is none: when a file was changed says nothing about the course.
fn is_date(field: &str) -> bool {
    field != "updated_at" && (field.ends_with("_at") || field.ends_with("_on"))
}

fn describe_values(name: &str, is_date: bool, change: &Change, zone: &TimeZone) -> String {
    let show = |value: &Option<Value>| match value {
        // Grades stand on the course page only.
        _ if name == "score" => None,
        None => Some("none".to_owned()),
        Some(Value::String(text)) if is_date => Some(show_date(text, zone)),
        Some(Value::String(text)) if name == "hand-in state" => Some(text.replace('_', " ")),
        Some(Value::String(_)) if name == "text" || name == "version" => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Bool(is_so)) => Some(if *is_so { "yes" } else { "no" }.to_owned()),
        Some(_) => None,
    };
    let (old, new) = (show(&change.old), show(&change.new));
    let Some((old, new)) = old.zip(new) else {
        return format!("{name} changed");
    };
    let label = if name == "due date" { "due" } else { name };
    match change.new {
        Some(_) => format!("{label} {new}, was {old}"),
        None => format!("no {name}, was {old}"),
    }
}

fn show_date(text: &str, zone: &TimeZone) -> String {
    match (text.parse::<Timestamp>(), text.parse::<Date>()) {
        (Ok(at), _) => show_moment(at, zone),
        (_, Ok(day)) => day.strftime("%a %b %-d").to_string(),
        _ => text.to_owned(),
    }
}

/// One line for all, and one for each that did something else than the others.
fn sum_up_dates(name: &str, changes: &[&Change], zone: &TimeZone) -> Vec<String> {
    let count = changes.len();
    let mut moves: BTreeMap<String, usize> = BTreeMap::new();
    for change in changes {
        *moves.entry(describe_move(change, zone)).or_default() += 1;
    }
    let Some((common, fitting)) = moves.into_iter().max_by_key(|(_, count)| *count) else {
        return Vec::new();
    };
    let others = count - fitting;
    if others == 0 {
        return vec![match common.strip_prefix("moved ") {
            Some(distance) => format!("{count} {name}s moved, all {distance}"),
            None => format!("{count} {name}s {common}"),
        }];
    }
    if others >= MANY || others >= fitting {
        return vec![format!("{count} {name}s changed, not all by the same time")];
    }
    let mut lines = vec![format!(
        "{count} {name}s changed, {fitting} of them {common}"
    )];
    let others = changes
        .iter()
        .filter(|it| describe_move(it, zone) != common);
    lines.extend(others.map(|it| {
        let words = describe_values(name, true, it, zone);
        format!("\"{}\": {words}", it.title)
    }));
    lines
}

/// "moved 7 days later", by the clock on the wall: a week is a week also when summer time ends in it.
fn describe_move(change: &Change, zone: &TimeZone) -> String {
    let read = |value: &Option<Value>| -> Option<DateTime> {
        let text = value.as_ref()?.as_str()?;
        let moment = text.parse::<Timestamp>();
        let moment = moment.map(|at| at.to_zoned(zone.clone()).datetime());
        moment
            .or_else(|_| {
                text.parse::<Date>()
                    .map(|day| day.to_datetime(Time::midnight()))
            })
            .ok()
    };
    let (Some(old), Some(new)) = (read(&change.old), read(&change.new)) else {
        return if change.new.is_none() {
            "removed"
        } else {
            "set"
        }
        .to_owned();
    };
    let Ok(distance) = old.until((Unit::Day, new)) else {
        return "changed".to_owned();
    };
    let parts = [
        (i64::from(distance.get_days()), "day"),
        (i64::from(distance.get_hours()), "hour"),
        (distance.get_minutes(), "minute"),
        (distance.get_seconds(), "second"),
    ];
    let parts = parts.iter().filter(|(count, _)| *count != 0);
    let parts = parts.map(|(count, unit)| match count.abs() {
        1 => format!("1 {unit}"),
        count => format!("{count} {unit}s"),
    });
    let parts = parts.collect::<Vec<_>>().join(" and ");
    let direction = if distance.is_negative() {
        "earlier"
    } else {
        "later"
    };
    format!("moved {parts} {direction}")
}
