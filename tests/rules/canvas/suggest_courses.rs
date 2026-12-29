use jiff::Timestamp;
use rules::canvas::suggest_courses::{CourseFacts, suggest_course};

const NOW: &str = "2026-10-06T12:00:00Z";

fn at(text: &str) -> Option<Timestamp> {
    Some(text.parse().unwrap())
}

/// A class of this fall.
fn make_class() -> CourseFacts {
    CourseFacts {
        is_closed: false,
        is_past: false,
        is_student: Some(true),
        term_starts_at: at("2026-08-24T06:00:00Z"),
        term_ends_at: at("2026-12-18T07:00:00Z"),
        time_zone: Some("America/Denver".into()),
    }
}

#[test]
fn each_course_gets_a_tick_or_none_with_the_reason() {
    let class = make_class;
    let starting = |starts_at| CourseFacts {
        term_starts_at: at(starts_at),
        term_ends_at: None,
        ..class()
    };
    let ended = |ended_at| CourseFacts {
        term_ends_at: at(ended_at),
        ..class()
    };
    let no_dates = || CourseFacts {
        term_starts_at: None,
        term_ends_at: None,
        ..class()
    };
    let table = [
        // The term ends with the midnight after December 17 in Denver.
        (class(), true, "runs until Dec 17"),
        (
            CourseFacts {
                term_ends_at: at("2027-05-15T06:00:00Z"),
                ..class()
            },
            true,
            "runs until May 14, 2027",
        ),
        (starting("2026-08-24T06:00:00Z"), true, "has begun"),
        (starting("2026-12-05T12:00:00Z"), true, "starts on Dec 5"),
        (
            starting("2026-12-05T12:00:01Z"),
            false,
            "only starts in December",
        ),
        (
            starting("2027-01-11T07:00:00Z"),
            false,
            "only starts in January 2027",
        ),
        (ended("2026-05-16T06:00:00Z"), false, "ended in May"),
        // Still May 31 in Denver.
        (ended("2026-06-01T05:00:00Z"), false, "ended in May"),
        (
            ended("2025-12-19T07:00:00Z"),
            false,
            "ended in December 2025",
        ),
        (ended(NOW), false, "ended in October"),
        (no_dates(), false, "no term dates, probably not a class"),
        (
            CourseFacts {
                is_past: true,
                ..class()
            },
            false,
            "Canvas lists it as finished",
        ),
        (
            CourseFacts {
                is_closed: true,
                ..class()
            },
            false,
            "your school has closed it for now",
        ),
        (
            CourseFacts {
                is_student: Some(false),
                ..class()
            },
            false,
            "you are not a student here",
        ),
        (
            CourseFacts {
                is_student: None,
                ..class()
            },
            false,
            "Canvas doesn't say whether you are a student here",
        ),
    ];
    for (facts, is_suggested, reason) in table {
        let suggestion = suggest_course(&facts, NOW.parse().unwrap());
        assert_eq!(suggestion.reason, reason);
        assert_eq!(suggestion.is_suggested, is_suggested, "{reason}");
    }
}

#[test]
fn what_has_ended_is_older_also_when_canvas_still_lists_it_as_active() {
    let is_older = |facts| suggest_course(&facts, NOW.parse().unwrap()).is_older;
    assert!(!is_older(make_class()));
    let ended = || CourseFacts {
        term_ends_at: at("2026-05-16T06:00:00Z"),
        ..make_class()
    };
    assert!(is_older(ended()));
    let closed = CourseFacts {
        is_closed: true,
        ..ended()
    };
    assert_eq!(
        suggest_course(&closed, NOW.parse().unwrap()).reason,
        "ended in May"
    );
    assert!(is_older(CourseFacts {
        is_past: true,
        ..make_class()
    }));
}

#[test]
fn an_unknown_time_zone_is_read_as_utc() {
    let facts = CourseFacts {
        time_zone: Some("Made/Up".into()),
        ..make_class()
    };
    let suggestion = suggest_course(&facts, NOW.parse().unwrap());
    assert_eq!(suggestion.reason, "runs until Dec 18");
}
