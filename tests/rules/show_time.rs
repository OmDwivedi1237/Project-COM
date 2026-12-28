use jiff::Timestamp;
use jiff::tz::TimeZone;
use rules::show_time::{show_moment, show_recent};

const NOW: &str = "2026-10-06T20:10:00Z"; // Tuesday, 2:10 in the afternoon in Denver

#[test]
fn a_time_of_the_day_stands_alone_and_one_of_the_night_has_am_or_pm() {
    let zone = TimeZone::get("America/Denver").unwrap();
    for (at, moment, recent) in [
        (NOW, "Tue Oct 6, 2:10", "2:10"),
        ("2026-10-06T14:00:00Z", "Tue Oct 6, 8:00", "8:00"),
        ("2026-10-06T13:59:59Z", "Tue Oct 6, 7:59 am", "7:59 am"),
        ("2026-10-06T01:59:00Z", "Mon Oct 5, 7:59", "Mon 7:59"),
        ("2026-10-06T02:00:00Z", "Mon Oct 5, 8:00 pm", "Mon 8:00 pm"),
        // A week ago it would be Tuesday again.
        ("2026-09-30T20:10:00Z", "Wed Sep 30, 2:10", "Wed 2:10"),
        (
            "2026-09-29T20:10:00Z",
            "Tue Sep 29, 2:10",
            "Tue Sep 29, 2:10",
        ),
        ("2026-10-06T06:30:00Z", "Tue Oct 6, 12:30 am", "12:30 am"),
    ] {
        let read = |text: &str| text.parse::<Timestamp>().unwrap();
        assert_eq!(show_moment(read(at), &zone), moment);
        assert_eq!(show_recent(read(at), read(NOW), &zone), recent);
    }
    let midnight = show_moment("2026-10-07T06:00:00Z".parse().unwrap(), &zone);
    assert_eq!(midnight, "Tue Oct 6, 12:00 am (midnight tonight)");
}
