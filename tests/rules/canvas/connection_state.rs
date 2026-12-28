use jiff::tz::TimeZone;
use rules::canvas::connection_state::ConnectionState::{
    Blocked, Expired, Expiring, Offline, Working,
};
use rules::canvas::connection_state::{LastTry, find_connection_state};
use rules::canvas::expiry_reminder::{count_days_left, find_reminder};

#[test]
fn the_first_state_that_is_true_counts() {
    use LastTry::{NoAnswer, Refused, Worked};
    for (has_login, last_try, days_left, state) in [
        (true, Worked, Some(30), Working),
        (true, Worked, Some(8), Working),
        (true, Worked, Some(7), Expiring),
        (true, Worked, Some(0), Expiring),
        // The day has passed, and Canvas still accepts the token.
        (true, Worked, Some(-3), Expiring),
        // A login that isn't a token has no last day.
        (true, Worked, None, Working),
        (true, NoAnswer, Some(30), Offline),
        (true, NoAnswer, Some(1), Offline),
        (true, NoAnswer, None, Offline),
        (true, LastTry::Blocked, Some(1), Blocked),
        (true, Refused, Some(30), Expired),
        (true, Refused, None, Expired),
        (false, Worked, None, Expired),
        (false, NoAnswer, None, Expired),
        (false, LastTry::Blocked, None, Expired),
    ] {
        let found = find_connection_state(has_login, last_try, days_left);
        assert_eq!(found, state, "{has_login} {last_try:?} {days_left:?}");
    }
}

#[test]
fn days_are_counted_by_the_calendar_of_the_school() {
    let expires_on = "2026-10-08".parse().unwrap();
    // Still Monday evening in Denver, and Tuesday in Berlin.
    let now = "2026-10-06T03:00:00Z".parse().unwrap();
    for (zone, days) in [("America/Denver", 3), ("Europe/Berlin", 2)] {
        let zone = TimeZone::get(zone).unwrap();
        assert_eq!(count_days_left(expires_on, now, &zone), days);
    }
    // Over the end of summer time, and into the past.
    let zone = TimeZone::get("America/Denver").unwrap();
    let november = "2026-11-05".parse().unwrap();
    let evening = "2026-10-30T05:30:00Z".parse().unwrap();
    assert_eq!(count_days_left(november, evening, &zone), 7);
    let later = "2026-11-07T18:00:00Z".parse().unwrap();
    assert_eq!(count_days_left(november, later, &zone), -2);
}

#[test]
fn each_reminder_is_given_once_and_after_a_gap_only_the_nearest_one() {
    let give = |days: &[i32]| -> Vec<Option<i32>> {
        let mut given = None;
        let days = days.iter().map(|days_left| {
            let reminder = find_reminder(*days_left, given);
            given = reminder.or(given);
            reminder
        });
        days.collect()
    };
    let (seven, three, one) = (Some(7), Some(3), Some(1));
    assert_eq!(
        give(&[9, 8, 7, 7, 6, 5, 4, 3, 3, 2, 1, 1, 0, -1]),
        [
            None, None, seven, None, None, None, None, three, None, None, one, None, None, None
        ]
    );
    // The PC was off for 5 days.
    assert_eq!(give(&[7, 2, 1]), [seven, three, one]);
    assert_eq!(give(&[8, 3, 2]), [None, three, None]);
    assert_eq!(give(&[6, 1]), [seven, one]);
    assert_eq!(give(&[0, -4]), [one, None]);
}
