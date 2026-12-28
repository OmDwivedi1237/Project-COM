use jiff::{SignedDuration, Timestamp};

/// After waking up or starting, a run that is younger than this is enough.
const FRESH: SignedDuration = SignedDuration::from_mins(10);
const DEADLINE_IS_NEAR: SignedDuration = SignedDuration::from_hours(72);
const PAUSE_NEAR_DEADLINE: SignedDuration = SignedDuration::from_mins(30);
const A_DAY: SignedDuration = SignedDuration::from_hours(24);
const SHORTEST_WAIT: SignedDuration = SignedDuration::from_mins(2);
const LONGEST_WAIT: SignedDuration = SignedDuration::from_mins(10);

/// Why the last run didn't get through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Trouble {
    None,
    /// Offline, a busy Canvas, or a program that ended in the middle.
    Passing {
        since: Timestamp,
    },
    /// Canvas refuses the login. Asking again and again changes nothing.
    NeedsStudent,
}

/// One kind of one course.
#[derive(Debug, Clone, Copy)]
pub struct PartFacts {
    pub last_read_at: Option<Timestamp>,
    /// Closed by the school, or it took hundreds of questions.
    pub is_daily: bool,
    /// Of its course.
    pub next_due_at: Option<Timestamp>,
}

/// A failed run is tried again after as long as the trouble has lasted, but at least after 2 and at most after 10 minutes:
/// at minute 2, 4, 8, 16, 26, 36. So a laptop that finds its wifi again is up to date soon, and a Canvas that is down gets
/// six visits in an hour. Waking up and starting don't wait for that.
pub fn is_run_due(
    last_started_at: Option<Timestamp>,
    trouble: Trouble,
    is_fresh_start: bool,
    has_due_part: bool,
    sync_minutes: u32,
    now: Timestamp,
) -> bool {
    let Some(last) = last_started_at else {
        return true;
    };
    let age = find_age(last, now);
    let is_hour_over = age >= SignedDuration::from_mins(sync_minutes.into());
    if is_fresh_start && age > FRESH {
        return true;
    }
    match trouble {
        Trouble::None => is_hour_over || has_due_part,
        Trouble::Passing { since } => {
            age >= last
                .duration_since(since)
                .clamp(SHORTEST_WAIT, LONGEST_WAIT)
        }
        Trouble::NeedsStudent => is_hour_over,
    }
}

pub fn is_part_due(
    part: PartFacts,
    is_fresh_start: bool,
    sync_minutes: u32,
    now: Timestamp,
) -> bool {
    let Some(last) = part.last_read_at else {
        return true;
    };
    let is_near = |due_at: Timestamp| due_at.duration_since(now) <= DEADLINE_IS_NEAR;
    let pause = SignedDuration::from_mins(sync_minutes.into());
    let pause = if part.is_daily {
        A_DAY
    } else if is_fresh_start {
        return find_age(last, now) > FRESH;
    } else if part.next_due_at.is_some_and(is_near) {
        pause.min(PAUSE_NEAR_DEADLINE)
    } else {
        pause
    };
    find_age(last, now) >= pause
}

/// A moment in the future is old too, because then the clock was wrong.
fn find_age(last: Timestamp, now: Timestamp) -> SignedDuration {
    now.duration_since(last).abs()
}
