use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, Unit};

const REMINDER_DAYS: [i32; 3] = [7, 3, 1];

/// By the calendar of the school. Below zero, the day has passed.
pub fn count_days_left(expires_on: Date, now: Timestamp, zone: &TimeZone) -> i32 {
    let today = now.to_zoned(zone.clone()).date();
    // Two days that exist are never too far apart for a number of days.
    let left = today.until((Unit::Day, expires_on));
    left.map_or(0, |left| left.get_days())
}

/// From the first reminder on.
pub fn is_ending(days_left: i32) -> bool {
    days_left <= REMINDER_DAYS[0]
}

/// Which of the three to give now. `given` is the last one that this token got. After a gap only the nearest one is left.
pub fn find_reminder(days_left: i32, given: Option<i32>) -> Option<i32> {
    let reached = REMINDER_DAYS.into_iter().filter(|days| days_left <= *days);
    let nearest = reached.min()?;
    given.is_none_or(|given| nearest < given).then_some(nearest)
}
