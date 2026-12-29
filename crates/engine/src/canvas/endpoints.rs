//! Every address that the app asks Canvas for. The numbers in them come from `map_records`, so they are only digits.
use jiff::{SignedDuration, Timestamp};

pub const WHO_AM_I: &str = "/api/v1/users/self";

/// `state` is `active` or `completed`.
pub fn list_courses(state: &str) -> String {
    format!(
        "/api/v1/courses?enrollment_state={state}&include[]=term&include[]=syllabus_body&per_page=100"
    )
}

pub fn list_assignments(course: &str) -> String {
    format!("/api/v1/courses/{course}/assignments?include[]=submission&per_page=100")
}

pub fn list_modules(course: &str) -> String {
    format!(
        "/api/v1/courses/{course}/modules?include[]=items&include[]=content_details&per_page=100"
    )
}

pub fn list_module_items(course: &str, module: u64) -> String {
    format!("/api/v1/courses/{course}/modules/{module}/items?per_page=100")
}

pub fn list_files(course: &str) -> String {
    format!("/api/v1/courses/{course}/files?per_page=100")
}

pub fn file(course: &str, file: &str) -> String {
    format!("/api/v1/courses/{course}/files/{file}")
}

pub fn list_pages(course: &str) -> String {
    format!("/api/v1/courses/{course}/pages?include[]=body&per_page=100")
}

pub fn front_page(course: &str) -> String {
    format!("/api/v1/courses/{course}/front_page")
}

/// Without dates Canvas gives only the last 14 days. They never move, not with the day and not with a term that the school
/// changes, or old announcements would look removed.
pub fn list_announcements(course: &str, first_seen_at: Timestamp) -> String {
    let ten_years = SignedDuration::from_hours(24 * 3650);
    let (start, end) = (first_seen_at - ten_years, first_seen_at + ten_years);
    format!(
        "/api/v1/announcements?context_codes[]=course_{course}&start_date={start}&end_date={end}&per_page=100"
    )
}

/// Not `type=assignment`: the list of assignments has them already.
pub fn list_calendar_events(course: &str) -> String {
    format!(
        "/api/v1/calendar_events?all_events=true&type=event&context_codes[]=course_{course}&per_page=100"
    )
}
