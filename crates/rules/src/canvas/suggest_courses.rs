//! Which courses are probably classes of now. Canvas doesn't say which ones give no credit, so this is a guess, and its
//! reason always stands beside it.
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

const SOON: SignedDuration = SignedDuration::from_hours(24 * 60);

/// `None`: the source doesn't say.
pub struct CourseFacts {
    pub is_closed: bool,
    /// Canvas lists the student's part in it as completed.
    pub is_past: bool,
    pub is_student: Option<bool>,
    pub term_starts_at: Option<Timestamp>,
    pub term_ends_at: Option<Timestamp>,
    pub time_zone: Option<String>,
}

pub struct Suggestion {
    pub is_suggested: bool,
    /// Shown only when the student asks for it.
    pub is_older: bool,
    /// Goes on from the name of the course: "ended in May".
    pub reason: String,
}

pub fn suggest_course(facts: &CourseFacts, now: Timestamp) -> Suggestion {
    let ended_at = facts.term_ends_at.filter(|end| *end <= now);
    let (is_suggested, reason) = judge(facts, ended_at, now);
    Suggestion {
        is_suggested,
        is_older: ended_at.is_some() || facts.is_past,
        reason,
    }
}

/// The first reason that is true counts.
fn judge(facts: &CourseFacts, ended_at: Option<Timestamp>, now: Timestamp) -> (bool, String) {
    let zone = facts.time_zone.as_deref();
    let zone = zone.and_then(|name| TimeZone::get(name).ok());
    let zone = zone.unwrap_or(TimeZone::UTC);
    let show = |at: Timestamp, format| at.to_zoned(zone.clone()).strftime(format).to_string();
    // A term ends with a midnight, which is the evening of the day before.
    let before = |end: Timestamp| end - SignedDuration::from_secs(1);
    let is_this_year = |at| show(at, "%Y") == show(now, "%Y");
    let show_month = |at| show(at, if is_this_year(at) { "%B" } else { "%B %Y" });
    let show_day = |at| {
        show(
            at,
            if is_this_year(at) {
                "%b %-d"
            } else {
                "%b %-d, %Y"
            },
        )
    };
    let later = facts.term_starts_at.filter(|start| *start > now);

    if let Some(end) = ended_at {
        return (false, format!("ended in {}", show_month(before(end))));
    }
    let refusal = if facts.is_past {
        "Canvas lists it as finished"
    } else if facts.is_closed {
        "your school has closed it for now"
    } else if facts.is_student == Some(false) {
        "you are not a student here"
    } else if facts.term_starts_at.is_none() && facts.term_ends_at.is_none() {
        "no term dates, probably not a class"
    } else if facts.is_student.is_none() {
        "Canvas doesn't say whether you are a student here"
    } else {
        return match (later, facts.term_ends_at) {
            (Some(start), _) if start.duration_since(now) > SOON => {
                (false, format!("only starts in {}", show_month(start)))
            }
            (Some(start), _) => (true, format!("starts on {}", show_day(start))),
            (None, Some(end)) => (true, format!("runs until {}", show_day(before(end)))),
            (None, None) => (true, "has begun".to_owned()),
        };
    };
    (false, refusal.to_owned())
}
