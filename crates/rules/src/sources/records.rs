//! What a source tells about a course. No words of Canvas: a calendar link must be able to fill the same form.
//!
//! `None` means "this source does not say", never "no". A stored payload of an older version must still be read, so a
//! new field is an `Option` or has a default. Nothing here may change with every request, like a signed address of a
//! file, or every sync would report changes.
use std::fmt;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Assignment,
    Module,
    Page,
    File,
    Announcement,
    Syllabus,
    CalendarEvent,
}

impl RecordKind {
    pub const ALL: [Self; 7] = [
        Self::Assignment,
        Self::Module,
        Self::Page,
        Self::File,
        Self::Announcement,
        Self::Syllabus,
        Self::CalendarEvent,
    ];

    /// One, and several of them.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Self::Assignment => ("assignment", "assignments"),
            Self::Module => ("module", "modules"),
            Self::Page => ("page", "pages"),
            Self::File => ("file", "files"),
            Self::Announcement => ("announcement", "announcements"),
            Self::Syllabus => ("syllabus", "syllabus"),
            Self::CalendarEvent => ("calendar event", "calendar events"),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct RecordInput {
    /// The source's own id. Two items with the same title stay two.
    pub external_id: String,
    pub title: String,
    pub web_url: Option<String>,
    pub due_at: Option<Timestamp>,
    pub payload: Payload,
}

/// Without the title, the text and the score.
impl fmt::Debug for RecordInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} {}", self.payload.kind(), self.external_id)
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Payload {
    Assignment(AssignmentPayload),
    Module(ModulePayload),
    Page(PagePayload),
    File(FilePayload),
    Announcement(AnnouncementPayload),
    Syllabus(SyllabusPayload),
    CalendarEvent(CalendarEventPayload),
}

impl Payload {
    pub fn kind(&self) -> RecordKind {
        match self {
            Self::Assignment(_) => RecordKind::Assignment,
            Self::Module(_) => RecordKind::Module,
            Self::Page(_) => RecordKind::Page,
            Self::File(_) => RecordKind::File,
            Self::Announcement(_) => RecordKind::Announcement,
            Self::Syllabus(_) => RecordKind::Syllabus,
            Self::CalendarEvent(_) => RecordKind::CalendarEvent,
        }
    }

    /// A text that the source holds back now, for example of a locked page, stays as it is known. An emptied one is `""`.
    pub fn keep_text(&mut self, known: &Self) {
        let (new, old) = match (self, known) {
            (Self::Assignment(new), Self::Assignment(old)) => {
                (&mut new.description_html, &old.description_html)
            }
            (Self::Page(new), Self::Page(old)) => (&mut new.body_html, &old.body_html),
            (Self::Announcement(new), Self::Announcement(old)) => {
                (&mut new.body_html, &old.body_html)
            }
            (Self::Syllabus(new), Self::Syllabus(old)) => (&mut new.body_html, &old.body_html),
            (Self::CalendarEvent(new), Self::CalendarEvent(old)) => {
                (&mut new.description_html, &old.description_html)
            }
            _ => return,
        };
        if new.is_none() {
            new.clone_from(old);
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssignmentPayload {
    pub description_html: Option<String>,
    /// Numbers of grades stay text, "8.33".
    pub points_possible: Option<String>,
    pub opens_at: Option<Timestamp>,
    pub closes_at: Option<Timestamp>,
    pub hand_in_types: Vec<String>,
    pub submission: Option<Submission>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Submission {
    pub state: HandInState,
    pub submitted_at: Option<Timestamp>,
    pub score: Option<String>,
    pub is_late: Option<bool>,
    pub is_missing: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandInState {
    HandedIn,
    NotHandedIn,
    Graded,
    Excused,
    Unknown,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModulePayload {
    /// Its place among the modules of the course.
    pub position: Option<u32>,
    pub items: Vec<ModuleItem>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleItem {
    pub external_id: String,
    pub title: Option<String>,
    /// In the words of the source: a file, a page, a link.
    pub item_type: Option<String>,
    /// The `external_id` of what it leads to.
    pub content_id: Option<String>,
    pub web_url: Option<String>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PagePayload {
    pub body_html: Option<String>,
    pub updated_at: Option<Timestamp>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilePayload {
    pub size_bytes: Option<u64>,
    pub media_type: Option<String>,
    pub updated_at: Option<Timestamp>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnnouncementPayload {
    pub body_html: Option<String>,
    pub posted_at: Option<Timestamp>,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SyllabusPayload {
    pub body_html: Option<String>,
}

/// Most events are no deadlines, so `due_at` of the record stays empty.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalendarEventPayload {
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    /// Instead of the two above, for a whole day.
    pub starts_on: Option<jiff::civil::Date>,
    pub place: Option<String>,
    pub description_html: Option<String>,
}
