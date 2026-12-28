//! Canvas's words, and what they are called in the app. Only what stays the same from answer to answer is taken: no signed
//! address of a file, no thumbnail, no count of unread things.
//!
//! Only the number of an item is a must. An item with a field of another type is skipped by the client.
use std::fmt;

use jiff::Timestamp;
use jiff::civil::Date;
use rules::canvas::course_text::drop_signatures;
use rules::sources::records::{
    AnnouncementPayload, AssignmentPayload, CalendarEventPayload, FilePayload, HandInState,
    ModuleItem, ModulePayload, PagePayload, Payload, RecordInput, Submission, SyllabusPayload,
};
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Number;

const NO_TITLE: &str = "Untitled";

/// Where an item was found.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    /// `https://school.instructure.com`
    pub origin: &'a str,
    pub course_id: &'a str,
}

impl Place<'_> {
    fn clean(self, html: Option<String>) -> Option<String> {
        html.map(|html| drop_signatures(&html, self.origin))
    }

    fn make_url(self, path: &str) -> Option<String> {
        Some(format!("{}/courses/{}/{path}", self.origin, self.course_id))
    }
}

fn make_record(
    id: impl ToString,
    title: Option<String>,
    web_url: Option<String>,
    payload: Payload,
) -> RecordInput {
    RecordInput {
        external_id: id.to_string(),
        title: title.unwrap_or_else(|| NO_TITLE.to_owned()),
        web_url,
        due_at: None,
        payload,
    }
}

#[derive(Deserialize)]
pub(super) struct PersonAnswer {
    id: u64,
    name: Option<String>,
    time_zone: Option<String>,
}

#[derive(Clone, PartialEq)]
pub struct CanvasPerson {
    pub external_id: String,
    pub name: Option<String>,
    pub time_zone: Option<String>,
}

impl From<PersonAnswer> for CanvasPerson {
    fn from(person: PersonAnswer) -> Self {
        Self {
            external_id: person.id.to_string(),
            name: person.name,
            time_zone: person.time_zone,
        }
    }
}

#[derive(Deserialize)]
pub(super) struct CourseAnswer {
    id: u64,
    name: Option<String>,
    course_code: Option<String>,
    time_zone: Option<String>,
    syllabus_body: Option<String>,
    access_restricted_by_date: Option<bool>,
    term: Option<TermAnswer>,
    enrollments: Option<Vec<EnrollmentAnswer>>,
}

#[derive(Default, Deserialize)]
struct TermAnswer {
    name: Option<String>,
    start_at: Option<Timestamp>,
    end_at: Option<Timestamp>,
}

#[derive(Deserialize)]
struct EnrollmentAnswer {
    #[serde(rename = "type")]
    role: Option<String>,
}

#[derive(Clone, Default, PartialEq)]
pub struct CourseInput {
    pub external_id: String,
    /// The school has locked it. Then nearly everything else is empty, and what is stored stays as it is.
    pub is_closed: bool,
    pub name: Option<String>,
    pub code: Option<String>,
    pub term_name: Option<String>,
    pub term_starts_at: Option<Timestamp>,
    pub term_ends_at: Option<Timestamp>,
    pub time_zone: Option<String>,
    /// `false`: the user teaches it, or only looks on.
    pub is_student: Option<bool>,
    pub syllabus_html: Option<String>,
}

impl fmt::Debug for CourseInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "course {}", self.external_id)
    }
}

pub(super) fn map_course(course: CourseAnswer, origin: &str) -> CourseInput {
    let term = course.term.unwrap_or_default();
    let is_student = |roles: Vec<EnrollmentAnswer>| {
        let mut roles = roles.iter();
        roles.any(|it| it.role.as_deref() == Some("student"))
    };
    let roles = course.enrollments.filter(|roles| !roles.is_empty());
    CourseInput {
        external_id: course.id.to_string(),
        is_closed: course.access_restricted_by_date == Some(true) || course.name.is_none(),
        name: course.name,
        code: course.course_code,
        term_name: term.name,
        term_starts_at: term.start_at,
        term_ends_at: term.end_at,
        time_zone: course.time_zone,
        is_student: roles.map(is_student),
        syllabus_html: course
            .syllabus_body
            .map(|html| drop_signatures(&html, origin)),
    }
}

pub(super) fn map_syllabus(html: &str, place: Place) -> RecordInput {
    let payload = SyllabusPayload {
        body_html: Some(html.to_owned()),
    };
    make_record(
        place.course_id,
        Some("Syllabus".to_owned()),
        place.make_url("assignments/syllabus"),
        Payload::Syllabus(payload),
    )
}

#[derive(Deserialize)]
pub(super) struct AssignmentAnswer {
    id: u64,
    name: Option<String>,
    html_url: Option<String>,
    description: Option<String>,
    due_at: Option<Timestamp>,
    unlock_at: Option<Timestamp>,
    lock_at: Option<Timestamp>,
    points_possible: Option<Number>,
    submission_types: Option<Vec<String>>,
    submission: Option<SubmissionAnswer>,
}

#[derive(Deserialize)]
struct SubmissionAnswer {
    workflow_state: Option<String>,
    submitted_at: Option<Timestamp>,
    score: Option<Number>,
    excused: Option<bool>,
    late: Option<bool>,
    missing: Option<bool>,
}

pub(super) fn map_assignment(item: AssignmentAnswer, place: Place) -> RecordInput {
    let payload = AssignmentPayload {
        description_html: place.clean(item.description),
        points_possible: item.points_possible.map(|points| points.to_string()),
        opens_at: item.unlock_at,
        closes_at: item.lock_at,
        hand_in_types: item.submission_types.unwrap_or_default(),
        submission: item.submission.map(map_submission),
    };
    RecordInput {
        due_at: item.due_at,
        ..make_record(
            item.id,
            item.name,
            item.html_url,
            Payload::Assignment(payload),
        )
    }
}

fn map_submission(submission: SubmissionAnswer) -> Submission {
    let state = match submission.workflow_state.as_deref() {
        _ if submission.excused == Some(true) => HandInState::Excused,
        Some("graded") => HandInState::Graded,
        Some("submitted" | "pending_review") => HandInState::HandedIn,
        Some("unsubmitted") => HandInState::NotHandedIn,
        _ => HandInState::Unknown,
    };
    Submission {
        state,
        submitted_at: submission.submitted_at,
        score: submission.score.map(|score| score.to_string()),
        is_late: submission.late,
        is_missing: submission.missing,
    }
}

#[derive(Deserialize)]
pub(super) struct ModuleAnswer {
    pub id: u64,
    name: Option<String>,
    position: Option<u32>,
    /// Canvas leaves them out when there are many.
    pub items: Option<Vec<ModuleItemAnswer>>,
}

#[derive(Deserialize)]
pub(super) struct ModuleItemAnswer {
    id: u64,
    title: Option<String>,
    #[serde(rename = "type")]
    item_type: Option<String>,
    content_id: Option<u64>,
    html_url: Option<String>,
}

pub(super) fn map_module(module: ModuleAnswer, items: Vec<ModuleItemAnswer>) -> RecordInput {
    let items = items.into_iter().map(|item| ModuleItem {
        external_id: item.id.to_string(),
        title: item.title,
        item_type: item.item_type,
        content_id: item.content_id.map(|id| id.to_string()),
        web_url: item.html_url,
    });
    let payload = ModulePayload {
        position: module.position,
        items: items.collect(),
    };
    make_record(module.id, module.name, None, Payload::Module(payload))
}

#[derive(Deserialize)]
pub(super) struct PageAnswer {
    page_id: u64,
    title: Option<String>,
    html_url: Option<String>,
    body: Option<String>,
    updated_at: Option<Timestamp>,
}

pub(super) fn map_page(page: PageAnswer, place: Place) -> RecordInput {
    let payload = PagePayload {
        body_html: place.clean(page.body),
        updated_at: page.updated_at,
    };
    make_record(
        page.page_id,
        page.title,
        page.html_url,
        Payload::Page(payload),
    )
}

#[derive(Deserialize)]
pub(super) struct FileAnswer {
    id: u64,
    display_name: Option<String>,
    pub size: Option<u64>,
    #[serde(rename = "content-type")]
    content_type: Option<String>,
    updated_at: Option<Timestamp>,
    /// Signed, and good for a short time only. Empty if the file is locked.
    pub url: Option<String>,
}

pub(super) fn map_file(file: FileAnswer, place: Place) -> RecordInput {
    let payload = FilePayload {
        size_bytes: file.size,
        media_type: file.content_type,
        updated_at: file.updated_at,
    };
    let web_url = place.make_url(&format!("files/{}", file.id));
    make_record(file.id, file.display_name, web_url, Payload::File(payload))
}

#[derive(Deserialize)]
pub(super) struct AnnouncementAnswer {
    id: u64,
    title: Option<String>,
    html_url: Option<String>,
    message: Option<String>,
    posted_at: Option<Timestamp>,
}

pub(super) fn map_announcement(item: AnnouncementAnswer, place: Place) -> RecordInput {
    let payload = AnnouncementPayload {
        body_html: place.clean(item.message),
        posted_at: item.posted_at,
    };
    make_record(
        item.id,
        item.title,
        item.html_url,
        Payload::Announcement(payload),
    )
}

#[derive(Deserialize)]
pub(super) struct EventAnswer {
    id: EventId,
    title: Option<String>,
    html_url: Option<String>,
    description: Option<String>,
    start_at: Option<Timestamp>,
    end_at: Option<Timestamp>,
    all_day: Option<bool>,
    all_day_date: Option<Date>,
    location_name: Option<String>,
    assignment: Option<IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum EventId {
    Event(u64),
    /// `assignment_55`
    #[expect(dead_code)] // only its type counts
    Assignment(String),
}

/// `None` for an assignment, which the list of assignments has already.
pub(super) fn map_event(event: EventAnswer, place: Place) -> Option<RecordInput> {
    let (EventId::Event(id), None) = (event.id, event.assignment) else {
        return None;
    };
    let starts_on = event.all_day_date.filter(|_| event.all_day == Some(true));
    let keep_time = |time: Option<Timestamp>| time.filter(|_| starts_on.is_none());
    let payload = CalendarEventPayload {
        starts_at: keep_time(event.start_at),
        ends_at: keep_time(event.end_at),
        starts_on,
        place: event.location_name,
        description_html: place.clean(event.description),
    };
    let payload = Payload::CalendarEvent(payload);
    Some(make_record(id, event.title, event.html_url, payload))
}
