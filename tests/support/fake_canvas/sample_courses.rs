//! Made-up courses in the words of Canvas. The names of the fields are not confirmed yet: test 0A can change them.
use std::collections::BTreeMap;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

use super::state::FakeCourse;

const DATES: [&str; 5] = ["due_at", "unlock_at", "lock_at", "start_at", "end_at"];

impl FakeCourse {
    pub fn list(&mut self, name: &'static str) -> &mut Vec<Value> {
        self.lists.entry(name).or_default()
    }

    /// What a professor does who moves the whole plan.
    pub fn shift_dates(&mut self, days: i64) {
        let days = SignedDuration::from_hours(24 * days);
        for item in self.lists.values_mut().flatten() {
            for name in DATES {
                if let Some(date) = item[name].as_str() {
                    let date: Timestamp = date.parse().expect("a moment");
                    item[name] = json!(date + days);
                }
            }
        }
    }
}

/// Nothing in it yet. `state` is `active` or `completed`.
pub fn make_course(id: u64, code: &str, state: &str) -> FakeCourse {
    let info = json!({
        "id": id,
        "name": format!("{code} Made-up course"),
        "course_code": code,
        "time_zone": "America/Denver",
        "term": {
            "id": 1,
            "name": "Fall 2026",
            "start_at": "2026-08-24T06:00:00Z",
            "end_at": "2026-12-18T07:00:00Z",
        },
        "enrollments": [{ "type": "student", "enrollment_state": state, "computed_current_score": 91.5 }],
        "syllabus_body": null,
    });
    FakeCourse {
        info,
        lists: BTreeMap::new(),
    }
}

/// With the numbers of Sam's courses, but every word and score is another one.
pub fn make_courses_of_kim() -> Vec<FakeCourse> {
    let mut bio = make_bio();
    bio.info["name"] = json!("BIO 101 Evening course");
    bio.info["enrollments"][0]["computed_current_score"] = json!(62.25);
    bio.info["syllabus_body"] = json!("<p>Evening rules</p>");
    for item in bio.lists.values_mut().flatten() {
        for name in ["name", "title", "display_name"] {
            if let Some(title) = item[name].as_str() {
                item[name] = json!(format!("Evening {title}"));
            }
        }
    }
    bio.list("assignments")[0]["submission"]["score"] = json!(3.25);
    let mut chemistry = make_course(102, "CHE 102", "active");
    chemistry.info["name"] = json!("CHE 102 Evening course");
    vec![bio, chemistry, make_closed_course(103)]
}

/// All that Canvas says about a course that the school has locked.
pub fn make_closed_course(id: u64) -> FakeCourse {
    FakeCourse {
        info: json!({ "id": id, "access_restricted_by_date": true }),
        lists: BTreeMap::new(),
    }
}

/// Two or more items of each kind. One is full, and one has only what every item has. The texts link to the files 55, 56
/// and 57, and to number 99 on another site.
pub fn make_bio() -> FakeCourse {
    let mut course = make_course(101, "BIO 101", "active");
    course.info["syllabus_body"] = json!(
        "<p>Read <a href=\"ORIGIN/courses/101/files/55?verifier=SIGNATURE&amp;wrap=1\">this</a></p>"
    );
    course.lists = BTreeMap::from([
        ("assignments", make_assignments()),
        ("modules", make_modules()),
        ("files", make_files()),
        ("pages", make_pages()),
        ("announcements", make_announcements()),
        ("calendar_events", make_calendar_events()),
    ]);
    course
}

fn make_assignments() -> Vec<Value> {
    vec![
        json!({
            "id": 1,
            "name": "Essay",
            "html_url": "ORIGIN/courses/101/assignments/1",
            "description": "<p>Use <img src=\"ORIGIN/courses/101/files/56/preview?verifier=SIGNATURE\"></p>",
            "due_at": "2026-10-09T03:59:00Z",
            "unlock_at": "2026-10-01T06:00:00Z",
            "lock_at": "2026-10-12T05:59:00Z",
            "points_possible": 8.33,
            "submission_types": ["online_upload", "online_text_entry"],
            "submission": {
                "id": 900,
                "workflow_state": "graded",
                "submitted_at": "2026-10-08T20:00:00Z",
                "score": 7.5,
                "late": false,
                "missing": false,
                "seconds_late": 0,
                "preview_url": "ORIGIN/courses/101/assignments/1/submissions/7?preview=1&verifier=SIGNATURE",
            },
        }),
        json!({ "id": 2, "name": "Quiz" }),
        json!({ "id": 3, "name": "Quiz", "submission": { "workflow_state": "unsubmitted" } }),
    ]
}

fn make_modules() -> Vec<Value> {
    let item = |id: u64| json!({ "id": id, "title": format!("Part {id}"), "type": "SubHeader" });
    vec![
        json!({
            "id": 10,
            "name": "Week 1",
            "position": 1,
            "items_url": "ORIGIN/api/v1/courses/101/modules/10/items",
            "items": [
                {
                    "id": 100,
                    "title": "Slides",
                    "type": "File",
                    "content_id": 57,
                    "html_url": "ORIGIN/courses/101/modules/items/100",
                    "url": "ORIGIN/api/v1/courses/101/files/57",
                },
                { "id": 101 },
            ],
        }),
        json!({ "id": 11, "items": [item(110), item(111), item(112), item(113)] }),
    ]
}

fn make_files() -> Vec<Value> {
    vec![
        json!({
            "id": 55,
            "display_name": "Reading.pdf",
            "filename": "reading+1.pdf",
            "content-type": "application/pdf",
            "size": 2048,
            "updated_at": "2026-09-01T10:00:00Z",
            "url": "ORIGIN/files/55/download?download_frd=1&verifier=SIGNATURE",
            "thumbnail_url": "ORIGIN/images/thumbnails/55/SIGNATURE",
        }),
        json!({ "id": 56, "display_name": "Picture.png", "url": "ORIGIN/files/56/download?verifier=SIGNATURE" }),
        json!({ "id": 57, "url": "" }),
        json!({ "id": 58, "display_name": "Linked nowhere.txt" }),
        json!({ "id": 99, "display_name": "Linked on another site only.txt" }),
    ]
}

fn make_pages() -> Vec<Value> {
    vec![
        json!({
            "page_id": 20,
            "url": "home",
            "title": "Home",
            "html_url": "ORIGIN/courses/101/pages/home",
            "updated_at": "2026-09-02T10:00:00Z",
            "front_page": true,
            "body": "<a href=\"/courses/101/files/55/download?verifier=SIGNATURE\">Reading</a>\
                     <a href=\"https://other.example/courses/101/files/99\">Elsewhere</a>",
        }),
        json!({ "page_id": 21, "title": "Rules" }),
    ]
}

fn make_announcements() -> Vec<Value> {
    vec![
        json!({
            "id": 30,
            "title": "No class on Friday",
            "message": "<p>Enjoy it.</p>",
            "posted_at": "2026-10-05T15:00:00Z",
            "html_url": "ORIGIN/courses/101/discussion_topics/30",
            "unread_count": 3,
        }),
        // Before the term starts, and long before the last 14 days.
        json!({ "id": 31, "posted_at": "2026-08-10T15:00:00Z" }),
    ]
}

/// Canvas shows assignments in the calendar too.
fn make_calendar_events() -> Vec<Value> {
    vec![
        json!({
            "id": 40,
            "title": "Lab",
            "start_at": "2026-10-07T16:00:00Z",
            "end_at": "2026-10-07T18:00:00Z",
            "all_day": false,
            "all_day_date": null,
            "location_name": "Room 12",
            "description": "<p>Bring a coat.</p>",
            "html_url": "ORIGIN/calendar?event_id=40&include_contexts=course_101",
        }),
        json!({
            "id": 41,
            "title": "Reading day",
            "start_at": "2026-10-20T06:00:00Z",
            "end_at": "2026-10-20T06:00:00Z",
            "all_day": true,
            "all_day_date": "2026-10-20",
        }),
        json!({ "id": 42 }),
        json!({
            "id": "assignment_1",
            "title": "Essay",
            "start_at": "2026-10-09T03:59:00Z",
            "assignment": { "id": 1, "name": "Essay" },
        }),
    ]
}
