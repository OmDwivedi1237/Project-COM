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
    let mut lines = Vec::new();
    for (change, verb) in [
        (ChangeKind::Added, "added"),
        (ChangeKind::Removed, "no longer in Canvas:"),
        (ChangeKind::Returned, "back in Canvas:"),
    ] {
        let items: Vec<_> = changes.iter().filter(|it| it.change == change).collect();
        if items.len() >= MANY {
            lines.push(format!("{verb} {} items", items.len()));
            continue;
        }
        let name = |item: &&Change| format!("{verb} the {} \"{}\"", item.kind.name().0, item.title);
        lines.extend(items.iter().map(name));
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
        let is_date = is_date(field);
        if changes.len() < MANY {
            lines.extend(changes.iter().map(|it| describe(name, is_date, it, zone)));
        } else if is_date {
            lines.extend(sum_up_dates(name, &changes, zone));
        } else {
            lines.push(format!("{} {name}s changed", changes.len()));
        }
    }
    (!lines.is_empty()).then(|| format!("{course}: {}", lines.join("; ")))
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

fn describe(name: &str, is_date: bool, change: &Change, zone: &TimeZone) -> String {
    let show = |value: &Option<Value>| match value {
        None => Some("none".to_owned()),
        Some(Value::String(text)) if is_date => Some(show_date(text, zone)),
        Some(Value::String(text)) if name == "hand-in state" => Some(text.replace('_', " ")),
        Some(Value::String(_)) if name == "text" || name == "version" => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Bool(is_so)) => Some(if *is_so { "yes" } else { "no" }.to_owned()),
        Some(_) => None,
    };
    let title = &change.title;
    match (show(&change.old), show(&change.new)) {
        (Some(old), Some(new)) => format!("\"{title}\": {name} {old}, now {new}"),
        _ => format!("\"{title}\": {name} changed"),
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
    lines.extend(others.map(|it| describe(name, true, it, zone)));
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
