//! What the rest of the app may ask Canvas for. How the student logs in is not visible here.
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use jiff::Timestamp;
use rules::canvas::course_text::find_file_ids;
use rules::sources::records::{Payload, RecordInput, RecordKind};
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::time::timeout;

use super::client::{
    CanvasClient, CanvasList, LONGEST_READ, explain_blocked, explain_too_long, read_item,
    tell_skipped,
};
use super::endpoints;
use super::login::CanvasLogin;
use super::map_records::{
    CanvasPerson, CourseAnswer, CourseInput, FileAnswer, ModuleAnswer, PageAnswer, PersonAnswer,
    Place, map_announcement, map_assignment, map_course, map_event, map_file, map_module, map_page,
    map_syllabus,
};
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::public_fetch::{FetchLimits, Network, WebStream};

/// Each one is a question of its own. The newest ones are read.
// shortcut: the rest of a course with more linked files stays unread, until a real course has that many.
const MOST_LINKED_FILES: usize = 300;
/// The kinds that can lead to files. The syllabus comes with the course.
const KINDS_WITH_FILES: [RecordKind; 4] = [
    RecordKind::Module,
    RecordKind::Page,
    RecordKind::Assignment,
    RecordKind::Announcement,
];

/// One for each connection, kept and shared: "one question at a time" lives in its client.
pub struct CanvasSource {
    client: CanvasClient,
    origin: String,
}

#[derive(Debug, Clone, Copy)]
pub enum CourseState {
    Active,
    Completed,
}

#[derive(Debug)]
pub enum ReadResult {
    Ok(Found),
    /// The login works, and this page is closed.
    Blocked,
    /// Try again later, and change nothing.
    Failed(AppError),
}

pub struct Found {
    pub records: Vec<RecordInput>,
    /// `false`: nothing may be marked as removed.
    pub is_complete: bool,
    /// The list is closed, and these were found one by one. That can take hundreds of questions, so once a day is enough.
    pub is_list_closed: bool,
}

/// Numbers only, because the records hold texts and scores.
impl fmt::Debug for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (count, is_complete) = (self.records.len(), self.is_complete);
        write!(f, "{count} records, is_complete: {is_complete}")
    }
}

impl CanvasSource {
    /// `origin` comes from `normalize_address`.
    pub fn new(origin: &str, login: Arc<dyn CanvasLogin>, network: Network) -> Result<Self> {
        Ok(Self {
            client: CanvasClient::new(origin, login, network)?,
            origin: origin.to_owned(),
        })
    }

    pub async fn who_am_i(&self) -> Result<CanvasPerson> {
        let person: PersonAnswer = self.client.read_one(endpoints::WHO_AM_I).await?;
        Ok(person.into())
    }

    pub async fn list_courses(&self, state: CourseState) -> Result<CanvasList<CourseInput>> {
        let path = endpoints::list_courses(match state {
            CourseState::Active => "active",
            CourseState::Completed => "completed",
        });
        let list: CanvasList<CourseAnswer> = self.client.read_list(&path).await?;
        let courses = list.items.into_iter();
        Ok(CanvasList {
            items: courses
                .map(|course| map_course(course, &self.origin))
                .collect(),
            skipped: list.skipped,
        })
    }

    /// Everything of one kind. `first_seen_at` is when the app first saw this course.
    pub async fn read(
        &self,
        course: &CourseInput,
        first_seen_at: Timestamp,
        kind: RecordKind,
    ) -> ReadResult {
        // A locked course could answer with empty lists, and then everything in it would look removed.
        if course.is_closed {
            return ReadResult::Blocked;
        }
        let work = async {
            match kind {
                RecordKind::File => self.find_files(course, first_seen_at).await,
                _ => self.find(course, first_seen_at, kind).await,
            }
        };
        let found = timeout(LONGEST_READ, work).await;
        match found.unwrap_or_else(|_| Err(explain_too_long())) {
            Ok(found) => ReadResult::Ok(found),
            Err(error) if error.code == ErrorCode::Blocked => ReadResult::Blocked,
            Err(error) => ReadResult::Failed(error),
        }
    }

    /// With the size that Canvas says it has now. The address of a file is signed for a short time, so it is asked for
    /// each time. The ids are those of the records.
    pub async fn open_file(
        &self,
        course_id: &str,
        file_id: &str,
        limits: FetchLimits,
    ) -> Result<(Option<u64>, WebStream)> {
        let path = endpoints::file(course_id, file_id);
        let file: FileAnswer = self.client.read_one(&path).await?;
        let url = file.url.filter(|url| !url.is_empty());
        let url = url.ok_or_else(explain_blocked)?;
        Ok((file.size, self.client.open_file(&url, limits).await?))
    }

    fn place<'a>(&'a self, course: &'a CourseInput) -> Place<'a> {
        Place {
            origin: &self.origin,
            course_id: &course.external_id,
        }
    }

    async fn find(
        &self,
        course: &CourseInput,
        first_seen_at: Timestamp,
        kind: RecordKind,
    ) -> Result<Found> {
        let id = &course.external_id;
        let place = self.place(course);
        match kind {
            RecordKind::Assignment => {
                let path = endpoints::list_assignments(id);
                self.find_list(&path, |item| Some(map_assignment(item, place)))
                    .await
            }
            RecordKind::Module => self.find_modules(id).await,
            RecordKind::Page => self.find_pages(place).await,
            RecordKind::File => {
                let path = endpoints::list_files(id);
                self.find_list(&path, |item| Some(map_file(item, place)))
                    .await
            }
            RecordKind::Announcement => {
                let path = endpoints::list_announcements(id, first_seen_at);
                self.find_list(&path, |item| Some(map_announcement(item, place)))
                    .await
            }
            RecordKind::Syllabus => {
                // Without a text, Canvas doesn't say if there is none or if it is hidden.
                let html = course.syllabus_html.as_ref();
                Ok(Found {
                    records: html
                        .map(|html| map_syllabus(html, place))
                        .into_iter()
                        .collect(),
                    is_complete: html.is_some(),
                    is_list_closed: false,
                })
            }
            RecordKind::CalendarEvent => {
                let path = endpoints::list_calendar_events(id);
                self.find_list(&path, |item| map_event(item, place)).await
            }
        }
    }

    async fn find_list<T: DeserializeOwned>(
        &self,
        path: &str,
        map: impl Fn(T) -> Option<RecordInput>,
    ) -> Result<Found> {
        let list: CanvasList<T> = self.client.read_list(path).await?;
        Ok(Found {
            is_complete: list.is_complete(),
            is_list_closed: false,
            records: list.items.into_iter().filter_map(map).collect(),
        })
    }

    async fn find_modules(&self, course_id: &str) -> Result<Found> {
        let path = endpoints::list_modules(course_id);
        let list: CanvasList<ModuleAnswer> = self.client.read_list(&path).await?;
        let mut found = Found {
            records: Vec::new(),
            is_complete: list.is_complete(),
            is_list_closed: false,
        };
        for mut module in list.items {
            let items = match module.items.take() {
                Some(items) => items,
                None => {
                    let path = endpoints::list_module_items(course_id, module.id);
                    match skip_blocked(self.client.read_list(&path).await)? {
                        Some(list) if list.is_complete() => list.items,
                        // With a part of its items, the module would look changed.
                        _ => {
                            found.is_complete = false;
                            continue;
                        }
                    }
                }
            };
            found.records.push(map_module(module, items));
        }
        Ok(found)
    }

    /// The first page of a course is often open when the list of its pages is not.
    async fn find_pages(&self, place: Place<'_>) -> Result<Found> {
        let path = endpoints::list_pages(place.course_id);
        let list = self.find_list(&path, |page| Some(map_page(page, place)));
        let blocked = match list.await {
            Err(error) if error.code == ErrorCode::Blocked => error,
            found => return found,
        };
        let path = endpoints::front_page(place.course_id);
        let front: Option<PageAnswer> = skip_blocked(self.client.read_one(&path).await)?;
        let front = front.ok_or(blocked)?;
        Ok(Found {
            records: vec![map_page(front, place)],
            is_complete: false,
            is_list_closed: true,
        })
    }

    /// If the list is hidden, a single file may still open. So every file that the course leads to is asked for.
    async fn find_files(&self, course: &CourseInput, first_seen_at: Timestamp) -> Result<Found> {
        let mut problem = match self.find(course, first_seen_at, RecordKind::File).await {
            Err(error) if error.code == ErrorCode::Blocked => error,
            found => return found,
        };
        let syllabus = course.syllabus_html.as_deref().unwrap_or_default();
        let mut ids = find_file_ids(syllabus, &self.origin);
        for kind in KINDS_WITH_FILES {
            let found = self.find(course, first_seen_at, kind).await;
            for record in skip_blocked(found)?.iter().flat_map(|found| &found.records) {
                ids.extend(list_file_ids(record, &self.origin));
            }
        }
        let mut records = Vec::new();
        for id in ids.iter().rev().take(MOST_LINKED_FILES) {
            let id = id.to_string();
            let path = endpoints::file(&course.external_id, &id);
            let file: Option<Value> = match skip_blocked(self.client.read_one(&path).await) {
                // Only this file, or all of Canvas? If it still says who asks, only this file.
                Err(error) if error.code == ErrorCode::Offline => {
                    self.who_am_i().await?;
                    tell_skipped(&id);
                    problem = error;
                    None
                }
                file => file?,
            };
            let file = file.and_then(read_item);
            records.extend(file.map(|file| map_file(file, self.place(course))));
        }
        if records.is_empty() {
            return Err(problem);
        }
        Ok(Found {
            records,
            is_complete: false,
            is_list_closed: true,
        })
    }
}

/// `None` for what is closed or gone. Every other problem stops the reading.
fn skip_blocked<T>(answer: Result<T>) -> Result<Option<T>> {
    match answer {
        Ok(found) => Ok(Some(found)),
        Err(error) if matches!(error.code, ErrorCode::Blocked | ErrorCode::NotFound) => Ok(None),
        Err(error) => Err(error),
    }
}

fn list_file_ids(record: &RecordInput, origin: &str) -> BTreeSet<u64> {
    let html = match &record.payload {
        Payload::Module(module) => {
            let files = module.items.iter();
            let files = files.filter(|item| item.item_type.as_deref() == Some("File"));
            return files
                .filter_map(|item| item.content_id.as_ref()?.parse().ok())
                .collect();
        }
        Payload::Assignment(assignment) => &assignment.description_html,
        Payload::Page(page) => &page.body_html,
        Payload::Announcement(announcement) => &announcement.body_html,
        Payload::File(_) | Payload::Syllabus(_) | Payload::CalendarEvent(_) => &None,
    };
    find_file_ids(html.as_deref().unwrap_or_default(), origin)
}
