//! Moments in words, by the Plain Time Rule of DESIGN.md: from 8:00 to 7:59 without am or pm. The same as `show-time.ts`.
use jiff::civil::Time;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp, Unit};

/// "Thu Oct 8, 11:59 pm"
pub fn show_moment(at: Timestamp, zone: &TimeZone) -> String {
    let local = at.to_zoned(zone.clone());
    if local.time() == Time::midnight() {
        // "Tuesday at midnight" is read as the next evening. So it gets the date of the evening that it ends.
        let evening = (at - SignedDuration::from_secs(1)).to_zoned(zone.clone());
        let day = evening.strftime("%a %b %-d");
        return format!("{day}, 12:00 am (midnight tonight)");
    }
    format!(
        "{}, {}",
        local.strftime("%a %b %-d"),
        show_clock(local.time())
    )
}

/// As short as it can be and still clear: "2:10" today, "Tue 4:10" in the last days.
pub fn show_recent(at: Timestamp, now: Timestamp, zone: &TimeZone) -> String {
    let local = at.to_zoned(zone.clone());
    let today = now.to_zoned(zone.clone()).date();
    let days = local.date().until((Unit::Day, today));
    match days.map(|days| days.get_days()) {
        Ok(0) => show_clock(local.time()),
        Ok(1..=6) => format!("{} {}", local.strftime("%a"), show_clock(local.time())),
        _ => show_moment(at, zone),
    }
}

fn show_clock(time: Time) -> String {
    let format = match time.hour() {
        8..20 => "%-I:%M",
        _ => "%-I:%M %P",
    };
    time.strftime(format).to_string()
}
