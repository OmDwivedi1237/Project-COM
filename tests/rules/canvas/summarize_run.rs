use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use rules::canvas::summarize_run::{Change, summarize_run};
use rules::sources::compare_records::ChangeKind;
use rules::sources::records::RecordKind;
use serde_json::{Value, json};

fn summarize(changes: &[Change]) -> Option<String> {
    summarize_run("Bio", changes, &TimeZone::get("America/Denver").unwrap())
}

fn make(change: ChangeKind, title: &str) -> Change {
    Change {
        title: title.into(),
        kind: RecordKind::Assignment,
        change,
        field: None,
        old: None,
        new: None,
    }
}

fn change(title: &str, field: &str, old: Value, new: Value) -> Change {
    Change {
        field: Some(field.into()),
        old: (!old.is_null()).then_some(old),
        new: (!new.is_null()).then_some(new),
        ..make(ChangeKind::Changed, title)
    }
}

/// Due dates from October 6, 11:59 pm in Denver, all of them before summer time ends, each moved by so many hours.
fn move_dates(hours: &[i64]) -> Vec<Change> {
    let first: Timestamp = "2026-10-07T05:59:00Z".parse().unwrap();
    let moved = hours.iter().enumerate().map(|(day, hours)| {
        let old = first + SignedDuration::from_hours(24 * (day % 15) as i64);
        let new = old + SignedDuration::from_hours(*hours);
        change(&format!("Task {day}"), "due_at", json!(old), json!(new))
    });
    moved.collect()
}

#[test]
fn a_run_without_a_change_has_no_entry() {
    assert_eq!(summarize(&[]), None);
    // Nobody wants to hear of these.
    let noise = [
        change("Essay", "web_url", json!("a"), json!("b")),
        change("Week 1", "position", json!(1), json!(2)),
    ];
    assert_eq!(summarize(&noise), None);
}

#[test]
fn four_moved_dates_are_named_and_five_become_one_line() {
    let four = summarize(&move_dates(&[24; 4])).unwrap();
    assert!(four.starts_with(
        "Bio: \"Task 0\": due date Tue Oct 6, 11:59 pm, now Wed Oct 7, 11:59 pm; \"Task 1\": "
    ));
    assert_eq!(four.matches("due date").count(), 4);
    for (hours, words) in [
        (7 * 24, "7 days later"),
        (-24, "1 day earlier"),
        (-3, "3 hours earlier"),
        (25, "1 day and 1 hour later"),
    ] {
        let summary = summarize(&move_dates(&[hours; 5])).unwrap();
        assert_eq!(summary, format!("Bio: 5 due dates moved, all {words}"));
    }
}

#[test]
fn what_does_not_fit_the_common_move_is_named() {
    let mut hours = [7 * 24; 30];
    hours[3] = 24;
    assert_eq!(
        summarize(&move_dates(&hours)).unwrap(),
        "Bio: 30 due dates changed, 29 of them moved 7 days later; \
         \"Task 3\": due date Fri Oct 9, 11:59 pm, now Sat Oct 10, 11:59 pm"
    );
    let mut changes = move_dates(&[7 * 24; 5]);
    changes[0].new = None;
    assert_eq!(
        summarize(&changes).unwrap(),
        "Bio: 5 due dates changed, 4 of them moved 7 days later; \
         \"Task 0\": due date Tue Oct 6, 11:59 pm, now none"
    );
    let summary = summarize(&move_dates(&[24, 48, 72, 96, 120, 144]));
    assert_eq!(
        summary.unwrap(),
        "Bio: 6 due dates changed, not all by the same time"
    );
}

/// Summer time ends in Denver on November 1, 2026 and begins again on March 14, 2027.
#[test]
fn a_week_is_a_week_also_when_the_clocks_change() {
    for (old, new, words) in [
        // 11:59 pm stays 11:59 pm.
        (
            "2026-10-28T05:59:00Z",
            "2026-11-04T06:59:00Z",
            "7 days later",
        ),
        (
            "2026-11-04T06:59:00Z",
            "2026-10-28T05:59:00Z",
            "7 days earlier",
        ),
        (
            "2027-03-11T06:59:00Z",
            "2027-03-18T05:59:00Z",
            "7 days later",
        ),
        (
            "2027-03-18T05:59:00Z",
            "2027-03-11T06:59:00Z",
            "7 days earlier",
        ),
    ] {
        let mut changes = vec![change("Quiz", "due_at", json!(old), json!(new))];
        // Two on each side of the change of the clocks.
        let hours = if words.ends_with("later") { 168 } else { -168 };
        changes.extend(move_dates(&[hours; 4]));
        let summary = summarize(&changes).unwrap();
        assert_eq!(summary, format!("Bio: 5 due dates moved, all {words}"));
    }
}

#[test]
fn the_first_sync_is_one_line_and_a_few_new_things_are_named() {
    let many: Vec<_> = (0..40).map(|_| make(ChangeKind::Added, "Essay")).collect();
    assert_eq!(summarize(&many).unwrap(), "Bio: added 40 items");
    let few = [
        make(ChangeKind::Added, "Essay"),
        make(ChangeKind::Removed, "Quiz"),
        make(ChangeKind::Returned, "Lab"),
    ];
    assert_eq!(
        summarize(&few).unwrap(),
        "Bio: added the assignment \"Essay\"; no longer in Canvas: the assignment \"Quiz\"; \
         back in Canvas: the assignment \"Lab\""
    );
}

#[test]
fn other_fields_have_their_old_and_new_value_but_a_long_text_has_none() {
    let few = [
        change("Essay", "submission.score", json!("7.5"), json!("8")),
        change(
            "Essay",
            "submission.state",
            json!("not_handed_in"),
            json!("graded"),
        ),
        change(
            "Essay",
            "description_html",
            json!("<p>a</p>"),
            json!("<p>b</p>"),
        ),
        change(
            "Trip",
            "starts_on",
            json!("2026-10-06"),
            json!("2026-10-07"),
        ),
        // A title that looks like a day stays as it is.
        change(
            "2026-10-07",
            "title",
            json!("2026-10-06"),
            json!("2026-10-07"),
        ),
    ];
    assert_eq!(
        summarize(&few).unwrap(),
        "Bio: \"Essay\": text changed; \"Trip\": day Tue Oct 6, now Wed Oct 7; \
         \"Essay\": score 7.5, now 8; \"Essay\": hand-in state not handed in, now graded; \
         \"2026-10-07\": name 2026-10-06, now 2026-10-07"
    );
    let scores: Vec<_> = (0..5)
        .map(|_| change("Essay", "submission.score", Value::Null, json!("8")))
        .collect();
    assert_eq!(summarize(&scores).unwrap(), "Bio: 5 scores changed");
}
