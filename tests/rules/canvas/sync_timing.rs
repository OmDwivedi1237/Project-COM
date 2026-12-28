use jiff::{SignedDuration, Timestamp};
use rules::canvas::sync_timing::{PartFacts, Trouble, is_part_due, is_run_due};

const HOUR: u32 = 60;

fn now() -> Timestamp {
    "2026-10-06T12:00:00Z".parse().unwrap()
}

fn ago(minutes: i64) -> Timestamp {
    now() - SignedDuration::from_mins(minutes)
}

#[test]
fn a_quiet_course_is_read_each_hour_one_with_a_near_deadline_each_half_hour_and_a_closed_page_daily()
 {
    let near = Some(ago(-72 * 60));
    let far = Some(ago(-72 * 60 - 1));
    for (minutes, next_due_at, is_daily, sync_minutes, is_due) in [
        (59, None, false, HOUR, false),
        (60, None, false, HOUR, true),
        (59, far, false, HOUR, false),
        (29, near, false, HOUR, false),
        (30, near, false, HOUR, true),
        (29, None, false, 15, true),
        // The near deadline never makes it slower than the student wants it.
        (15, near, false, 15, true),
        (24 * 60 - 1, near, true, HOUR, false),
        (24 * 60, None, true, HOUR, true),
        // The clock was wrong, and went back.
        (-90, None, false, HOUR, true),
    ] {
        let part = PartFacts {
            last_read_at: Some(ago(minutes)),
            is_daily,
            next_due_at,
        };
        let found = is_part_due(part, false, sync_minutes, now());
        assert_eq!(found, is_due, "{minutes} {next_due_at:?} {is_daily}");
        // After waking up, everything but what is read once a day.
        let is_due = is_due || !is_daily;
        assert_eq!(is_part_due(part, true, sync_minutes, now()), is_due);
    }
    let just_read = PartFacts {
        last_read_at: Some(ago(10)),
        is_daily: false,
        next_due_at: near,
    };
    assert!(!is_part_due(just_read, true, HOUR, now()));
    let never = PartFacts {
        last_read_at: None,
        is_daily: false,
        next_due_at: None,
    };
    assert!(is_part_due(never, false, HOUR, now()));
}

#[test]
fn a_run_waits_for_its_time_and_a_fresh_start_for_ten_minutes() {
    for (minutes, is_fresh_start, has_due_part, is_due) in [
        (59, false, false, false),
        (60, false, false, true),
        (1, false, true, true),
        (10, true, false, false),
        (11, true, false, true),
        (5 * 24 * 60, true, true, true),
    ] {
        let last = Some(ago(minutes));
        let found = is_run_due(
            last,
            Trouble::None,
            is_fresh_start,
            has_due_part,
            HOUR,
            now(),
        );
        assert_eq!(found, is_due, "{minutes} {is_fresh_start} {has_due_part}");
    }
    assert!(is_run_due(None, Trouble::None, false, false, HOUR, now()));
}

#[test]
fn a_failed_run_is_tried_again_soon_and_then_less_and_less_often() {
    let mut last = now();
    let mut waits = Vec::new();
    for minute in 1..=45 {
        let at = now() + SignedDuration::from_mins(minute);
        let trouble = Trouble::Passing { since: now() };
        if is_run_due(Some(last), trouble, false, true, HOUR, at) {
            waits.push(at.duration_since(last).as_mins());
            last = at;
        }
    }
    assert_eq!(waits, [2, 2, 4, 8, 10, 10]);
}

#[test]
fn a_refused_login_is_tried_each_hour_and_after_a_fresh_start() {
    let is_due = |minutes, is_fresh_start| {
        let last = Some(ago(minutes));
        is_run_due(
            last,
            Trouble::NeedsStudent,
            is_fresh_start,
            true,
            HOUR,
            now(),
        )
    };
    assert!(!is_due(59, false));
    assert!(is_due(60, false));
    assert!(is_due(11, true));
}
