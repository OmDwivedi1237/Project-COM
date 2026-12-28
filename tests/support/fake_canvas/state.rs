//! A made-up Canvas with courses that a test can change. It uses the clock of the test, so an old login really fails.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use engine::canvas::canvas_source::CanvasSource;
use engine::canvas::login::{CanvasLogin, LoginKind};
use engine::canvas::token_login::TokenLogin;
use engine::core::secret::Secret;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

use super::sample_courses::{make_bio, make_closed_course, make_course, make_courses_of_kim};
use super::server::{Asked, FakeAnswer, FakeServer, allow_only};
use crate::fakes::TestClock;
use crate::simulated_official_login::SimulatedOfficialLogin;

pub const TOKEN_OF_SAM: &str = "made-up-token-of-sam";
/// Another person at the same school, who has courses of the same numbers with other things in them.
pub const TOKEN_OF_KIM: &str = "made-up-token-of-kim";
pub const RENEWAL_OF_SAM: &str = "made-up-renewal-of-sam";

pub const ALWAYS: usize = usize::MAX;
const ACCESS_LASTS: SignedDuration = SignedDuration::from_hours(1);
/// More items than this are left out of the list of modules, and have to be asked for.
const MOST_ITEMS_IN_A_MODULE: usize = 3;

pub struct FakeCanvas {
    pub server: FakeServer,
    state: SharedState,
}

pub type SharedState = Arc<Mutex<CanvasState>>;

pub struct CanvasState {
    pub clock: TestClock,
    pub courses: Vec<FakeCourse>,
    /// Who comes in with which token or access.
    pub logins: BTreeMap<String, FakeLogin>,
    /// `false`: the school has taken back its yes to the official login.
    pub is_approved: bool,
    pub renewal_takes: Duration,
    pub renewed: usize,
    pub page_size: usize,
    /// By how much the clock moves with each question.
    pub question_takes: SignedDuration,
    origin: String,
    troubles: Vec<Trouble>,
    answered: usize,
}

#[derive(Clone)]
pub struct FakeLogin {
    pub person: Value,
    pub ends_at: Option<Timestamp>,
    /// `None`: those of Sam, in the state.
    pub courses: Option<Vec<FakeCourse>>,
}

/// In the words of Canvas. `ORIGIN` in a text becomes the address of the server, `SIGNATURE` another word in each answer.
#[derive(Clone)]
pub struct FakeCourse {
    pub info: Value,
    /// `assignments`, `modules`, `files`, `pages`, `announcements`, `calendar_events`.
    pub lists: BTreeMap<&'static str, Vec<Value>>,
}

struct Trouble {
    part: String,
    times: usize,
    answer: FakeAnswer,
}

pub fn change_state<T>(state: &SharedState, change: impl FnOnce(&mut CanvasState) -> T) -> T {
    change(&mut state.lock().unwrap_or_else(PoisonError::into_inner))
}

impl FakeCanvas {
    /// Sam's Canvas: the course 101 with something of every kind, the empty 102, the closed 103, and 90 from last year.
    pub async fn start(clock: &TestClock) -> Self {
        let server = FakeServer::start().await;
        let person = |id: u64, name: &str, courses| FakeLogin {
            person: json!({ "id": id, "name": name, "time_zone": "America/Denver" }),
            ends_at: None,
            courses,
        };
        let state = Arc::new(Mutex::new(CanvasState {
            clock: clock.clone(),
            courses: vec![
                make_bio(),
                make_course(102, "ART 102", "active"),
                make_closed_course(103),
                make_course(90, "MAT 90", "completed"),
            ],
            logins: BTreeMap::from([
                (TOKEN_OF_SAM.to_owned(), person(7, "Sam Example", None)),
                (
                    TOKEN_OF_KIM.to_owned(),
                    person(8, "Kim Example", Some(make_courses_of_kim())),
                ),
            ]),
            is_approved: true,
            renewal_takes: Duration::ZERO,
            renewed: 0,
            page_size: 2,
            question_takes: SignedDuration::ZERO,
            origin: server.origin.clone(),
            troubles: Vec::new(),
            answered: 0,
        }));
        let shared = Arc::clone(&state);
        server.answer_with(move |asked| change_state(&shared, |state| state.answer(asked)));
        Self { server, state }
    }

    pub fn change<T>(&self, change: impl FnOnce(&mut CanvasState) -> T) -> T {
        change_state(&self.state, change)
    }

    /// The next answers to every address with `part` in it are this one.
    pub fn interfere(&self, part: &str, times: usize, answer: FakeAnswer) {
        let part = part.to_owned();
        let trouble = Trouble {
            part,
            times,
            answer,
        };
        self.change(|state| state.troubles.push(trouble));
    }

    pub fn end_troubles(&self) {
        self.change(|state| state.troubles.clear());
    }

    /// As Sam.
    pub fn connect(&self, kind: LoginKind) -> CanvasSource {
        match kind {
            LoginKind::Token => self.connect_with(TokenLogin::new(Secret::new(TOKEN_OF_SAM))),
            LoginKind::OfficialLogin => {
                self.connect_with(SimulatedOfficialLogin::new(Arc::clone(&self.state)))
            }
        }
    }

    pub fn connect_with(&self, login: impl CanvasLogin + 'static) -> CanvasSource {
        let network = allow_only(&[&self.server]);
        CanvasSource::new(&self.server.origin, Arc::new(login), network).expect("an address")
    }
}

impl CanvasState {
    pub fn course(&mut self, id: u64) -> &mut FakeCourse {
        let mut courses = self.courses.iter_mut();
        let course = courses.find(|course| course.info["id"] == id);
        course.expect("a course of the fake")
    }

    /// A new access for an hour, as the official login gives it. The old one works until its own end.
    pub fn renew(&mut self, renewal: &str) -> Option<(String, Timestamp)> {
        if !self.is_approved || renewal != RENEWAL_OF_SAM {
            return None;
        }
        self.renewed += 1;
        let access = format!("made-up-access-{}-of-sam", self.renewed);
        let ends_at = self.clock.now() + ACCESS_LASTS;
        let login = FakeLogin {
            ends_at: Some(ends_at),
            ..self.logins[TOKEN_OF_SAM].clone()
        };
        self.logins.insert(access.clone(), login);
        Some((access, ends_at))
    }

    fn answer(&mut self, asked: &Asked) -> FakeAnswer {
        let mut answer = self.find_answer(asked);
        self.clock.move_to(self.clock.now() + self.question_takes);
        self.answered += 1;
        let signature = format!("signed-{}", self.answered);
        let body = answer.body.replace("ORIGIN", &self.origin);
        answer.body = body.replace("SIGNATURE", &signature);
        answer
    }

    fn find_answer(&mut self, asked: &Asked) -> FakeAnswer {
        let mut troubles = self.troubles.iter_mut();
        let is_hit = |it: &&mut Trouble| it.times > 0 && asked.address.contains(&it.part);
        if let Some(trouble) = troubles.find(is_hit) {
            trouble.times -= 1;
            return trouble.answer.clone();
        }
        let access = asked.authorization.as_deref().unwrap_or_default();
        let login = self.logins.get(access.trim_start_matches("Bearer "));
        let now = self.clock.now();
        let is_open = |end| self.is_approved && now < end;
        let Some(login) = login.filter(|it| it.ends_at.is_none_or(is_open)) else {
            return FakeAnswer::status(401, "{}").with("content-type", "application/json");
        };
        let courses = login.courses.as_ref().unwrap_or(&self.courses);
        let (path, query) = asked
            .address
            .split_once('?')
            .unwrap_or((&asked.address, ""));
        let query: Vec<_> = query
            .split('&')
            .filter_map(|it| it.split_once('='))
            .collect();
        let parts: Vec<_> = path
            .trim_start_matches("/api/v1")
            .split('/')
            .skip(1)
            .collect();
        match parts[..] {
            ["users", "self"] => FakeAnswer::json(&login.person),
            ["files", id, "download"] => make_download(login, courses, id),
            _ => match self.find_items(courses, &parts, &query) {
                Some(Found::One(item)) => FakeAnswer::json(item),
                Some(Found::List(items)) => self.make_page(&asked.address, &query, items),
                None => FakeAnswer::status(404, "{}"),
            },
        }
    }

    fn find_items(
        &self,
        courses: &[FakeCourse],
        parts: &[&str],
        query: &[(&str, &str)],
    ) -> Option<Found> {
        let get = |name: &str| Some(query.iter().find(|(key, _)| *key == name)?.1);
        let list = |id: &str, name: &str| {
            let course = courses.iter().find(|course| has_id(&course.info, id))?;
            Some(course.lists.get(name).cloned().unwrap_or_default())
        };
        let list_of_context = |name| list(get("context_codes[]")?.strip_prefix("course_")?, name);
        let mut items = match *parts {
            ["courses"] => {
                let state = get("enrollment_state")?;
                let courses = courses.iter().map(|course| &course.info);
                let is_wanted = |info: &&Value| {
                    let own = info["enrollments"][0]["enrollment_state"].as_str();
                    own.unwrap_or("active") == state
                };
                courses.filter(is_wanted).cloned().collect()
            }
            ["courses", id, "front_page"] => {
                let pages = list(id, "pages")?.into_iter();
                let mut fronts = pages.filter(|page| page["front_page"] == true);
                return fronts.next().map(Found::One);
            }
            ["courses", id, "files", file] => {
                let mut files = list(id, "files")?.into_iter();
                let file = files.find(|it| has_id(it, file));
                return file.map(Found::One);
            }
            ["courses", id, "modules", module, "items"] => {
                let mut modules = list(id, "modules")?.into_iter();
                let module = modules.find(|it| has_id(it, module))?;
                return Some(Found::List(module["items"].as_array()?.clone()));
            }
            [
                "courses",
                id,
                name @ ("assignments" | "modules" | "files" | "pages"),
            ] => list(id, name)?,
            ["announcements"] => self.keep_dates(list_of_context("announcements")?, &get),
            ["calendar_events"] => {
                // Without `all_events`, only those of today.
                if get("all_events") != Some("true") {
                    return Some(Found::List(Vec::new()));
                }
                list_of_context("calendar_events")?
            }
            _ => return None,
        };
        let included: Vec<_> = query.iter().filter(|it| it.0 == "include[]").collect();
        for item in items.iter_mut().filter_map(Value::as_object_mut) {
            for name in ["term", "syllabus_body", "submission", "body", "items"] {
                if !included.iter().any(|it| it.1 == name) {
                    item.remove(name);
                }
            }
            if let Some(Value::Array(inside)) = item.get("items")
                && inside.len() > MOST_ITEMS_IN_A_MODULE
            {
                item.insert("items".to_owned(), Value::Null);
            }
        }
        Some(Found::List(items))
    }

    /// Without dates only the last 14 days, like Canvas.
    fn keep_dates<'a>(
        &self,
        items: Vec<Value>,
        get: &impl Fn(&str) -> Option<&'a str>,
    ) -> Vec<Value> {
        let read = |name| get(name).map(|text| text.parse::<Timestamp>().expect("a moment"));
        let now = self.clock.now();
        let start = read("start_date").unwrap_or(now - SignedDuration::from_hours(14 * 24));
        let end = read("end_date").unwrap_or(now);
        let is_inside = |item: &Value| {
            let posted = item["posted_at"].as_str().expect("a date");
            (start..=end).contains(&posted.parse().expect("a moment"))
        };
        items.into_iter().filter(is_inside).collect()
    }

    fn make_page(&self, address: &str, query: &[(&str, &str)], items: Vec<Value>) -> FakeAnswer {
        let get = |name: &str| {
            let found = query.iter().find(|(key, _)| *key == name);
            found.map(|(_, value)| value.parse::<usize>().expect("a number"))
        };
        let size = get("per_page").unwrap_or(10).min(self.page_size);
        let page = get("page").unwrap_or(1);
        let has_more = items.len() > page * size;
        let items: Vec<_> = items
            .into_iter()
            .skip((page - 1) * size)
            .take(size)
            .collect();
        let answer = FakeAnswer::json(Value::Array(items));
        if !has_more {
            return answer;
        }
        let base = address.split("&page=").next().unwrap_or(address);
        let next = format!("<{}{base}&page={}>; rel=\"next\"", self.origin, page + 1);
        answer.with("link", next)
    }
}

/// As long as Canvas says, and of the kind that it says. With the name of the student, so that nobody gets another's.
fn make_download(login: &FakeLogin, courses: &[FakeCourse], id: &str) -> FakeAnswer {
    let files = courses.iter().filter_map(|it| it.lists.get("files"));
    let file = files.flatten().find(|file| has_id(file, id));
    let size = file.and_then(|file| file["size"].as_u64()).unwrap_or(0) as usize;
    let kind = file.and_then(|file| file["content-type"].as_str());
    let name = login.person["name"].as_str().unwrap_or_default();
    let content = format!("Made-up content of file {id} for {name}");
    let answer = FakeAnswer::json(format!("{content:size$}"));
    answer.with("content-type", kind.unwrap_or("application/octet-stream"))
}

fn has_id(item: &Value, id: &str) -> bool {
    id.parse().is_ok_and(|id: u64| item["id"] == id)
}

enum Found {
    One(Value),
    List(Vec<Value>),
}
