//! Every request to Canvas. It only reads, one thing at a time, and the login goes to the saved origin alone.
use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue, LINK, RETRY_AFTER};
use reqwest::{Response, Url};
use rules::canvas::judge_answer::{
    Verdict, choose_wait_s, find_next_page, is_whole_link, judge_answer,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::sync::Mutex;
use tokio::time::{sleep, timeout};

use super::endpoints::WHO_AM_I;
use super::login::CanvasLogin;
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::public_fetch::{
    FetchLimits, Network, WebStream, find_redirect, has_login, open_public_url,
};

const TIMEOUT: Duration = Duration::from_secs(30);
/// For all pages of a list, or for one kind of a course, with all waits. The next sync tries again.
pub(super) const LONGEST_READ: Duration = Duration::from_secs(15 * 60);
const PAUSE_BEFORE_RETRY: Duration = Duration::from_secs(1);
const MOST_RETRIES: usize = 2;
/// Far more than a page of 100 items needs.
const LARGEST_ANSWER_BYTES: usize = 32 * 1024 * 1024;
/// 20,000 items. A list that never ends would keep the app busy forever.
const MOST_PAGES: usize = 200;
const MOST_REDIRECTS: usize = 5;

/// One for each connection. It asks one thing at a time, and Canvas slows down no one who does that. Only the bytes of an
/// opened file may still come in during the next question.
pub struct CanvasClient {
    origin: Url,
    login: Arc<dyn CanvasLogin>,
    network: Network,
    turn: Mutex<()>,
}

#[derive(Debug)]
pub struct CanvasList<T> {
    pub items: Vec<T>,
    /// Items that could not be read. With one of them the list is not complete, so nothing counts as removed.
    pub skipped: usize,
}

impl<T> CanvasList<T> {
    pub fn is_complete(&self) -> bool {
        self.skipped == 0
    }
}

#[derive(Clone, Copy)]
enum Wanted {
    Json,
    /// Not read here, and it may lead to another address.
    File(FetchLimits),
}

struct Answer {
    status: u16,
    headers: HeaderMap,
    body: Vec<u8>,
    file: Option<Response>,
}

impl CanvasClient {
    /// `origin` comes from `normalize_address`.
    pub fn new(origin: &str, login: Arc<dyn CanvasLogin>, network: Network) -> Result<Self> {
        let origin = Url::parse(origin).map_err(AppError::internal)?;
        Ok(Self {
            origin,
            login,
            network,
            turn: Mutex::new(()),
        })
    }

    /// One thing, like `/api/v1/users/self`.
    pub async fn read_one<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let answer = self.ask(self.make_url(path)?, Wanted::Json).await?;
        serde_json::from_slice(&answer.body).map_err(|_| unreadable("a field has another type"))
    }

    /// Every page of a list, or an error: a half-read one is never given back.
    pub async fn read_list<T: DeserializeOwned>(&self, path: &str) -> Result<CanvasList<T>> {
        let list = timeout(LONGEST_READ, self.read_pages(path)).await;
        list.unwrap_or_else(|_| Err(explain_too_long()))
    }

    async fn read_pages<T: DeserializeOwned>(&self, path: &str) -> Result<CanvasList<T>> {
        let mut list = CanvasList {
            items: Vec::new(),
            skipped: 0,
        };
        let mut url = self.make_url(path)?;
        for _ in 0..MOST_PAGES {
            let answer = self.ask(url.clone(), Wanted::Json).await;
            let answer = answer.map_err(|error| match error.code {
                // The page of the course is turned off.
                ErrorCode::NotFound => explain_blocked(),
                _ => error,
            })?;
            let page: Vec<Value> =
                serde_json::from_slice(&answer.body).map_err(|_| unreadable("not a list"))?;
            for item in page {
                match read_item(item) {
                    Some(item) => list.items.push(item),
                    None => list.skipped += 1,
                }
            }
            match find_next(&answer.headers)? {
                None => return Ok(list),
                Some(next) => url = self.make_url(&next)?,
            }
        }
        Err(unreadable("a list without an end"))
    }

    /// Canvas may lead to a file on another site. The login stays here.
    pub async fn open_file(&self, address: &str, limits: FetchLimits) -> Result<WebStream> {
        let mut url = self.make_url(address)?;
        for _ in 0..=MOST_REDIRECTS {
            let answer = self.ask(url, Wanted::File(limits)).await?;
            let response = answer.file.ok_or_else(|| unreadable("no file"))?;
            if !response.status().is_redirection() {
                return WebStream::new(response, limits.max_bytes);
            }
            let next = find_redirect(&response)?;
            if !self.is_ours(&next) {
                return open_public_url(&self.network, next.as_str(), limits).await;
            }
            url = next;
        }
        Err(unreadable("a file that leads on and on"))
    }

    /// A path, or a whole address that Canvas gave. Nothing outside the saved origin gets through.
    fn make_url(&self, address: &str) -> Result<Url> {
        let url = self.origin.join(address);
        let url = url.map_err(|_| unreadable("an address that is none"))?;
        if self.is_ours(&url) {
            Ok(url)
        } else {
            Err(unreadable("an address on another site"))
        }
    }

    /// A user name in the address would be sent as a login of its own.
    fn is_ours(&self, url: &Url) -> bool {
        url.origin() == self.origin.origin() && !has_login(url)
    }

    async fn ask(&self, url: Url, wanted: Wanted) -> Result<Answer> {
        let _turn = self.turn.lock().await;
        let mut answer = self.ask_patiently(&url, wanted).await?;
        if judge(&answer) == Verdict::Refused && self.login.renew_after_refusal().await? {
            answer = self.ask_patiently(&url, wanted).await?;
        }
        match judge(&answer) {
            Verdict::Good => Ok(answer),
            Verdict::Redirect if answer.file.is_some() => Ok(answer),
            Verdict::Refused if url.path() == WHO_AM_I => Err(explain_login(answer.status)),
            Verdict::Refused => Err(self.explain_refusal().await?),
            Verdict::Missing => Err(AppError::new(
                ErrorCode::NotFound,
                "Canvas doesn't have this any more.",
            )),
            // A sign-in page of the wifi, or maintenance.
            _ => Err(unreadable("an unexpected status")),
        }
    }

    /// Only this page, or the whole login? Asked every time, because an older answer may be out of date.
    async fn explain_refusal(&self) -> Result<AppError> {
        let url = self.make_url(WHO_AM_I)?;
        let answer = self.ask_patiently(&url, Wanted::Json).await?;
        Ok(match judge(&answer) {
            Verdict::Good => explain_blocked(),
            Verdict::Refused => explain_login(answer.status),
            _ => unreadable("no answer about the login"),
        })
    }

    /// Waits when Canvas is busy, and tries again when it can't be reached.
    async fn ask_patiently(&self, url: &Url, wanted: Wanted) -> Result<Answer> {
        let mut waits = 0;
        let mut retries = 0;
        loop {
            let problem = match self.ask_once(url, wanted).await? {
                Ok(answer) => match judge(&answer) {
                    Verdict::Busy => {
                        let asked = answer.headers.get(RETRY_AFTER);
                        let asked = asked.and_then(|value| value.to_str().ok());
                        let wait_s = choose_wait_s(waits, asked).ok_or_else(explain_busy)?;
                        waits += 1;
                        sleep(Duration::from_secs(wait_s)).await;
                        continue;
                    }
                    Verdict::Down => unreadable("Canvas has a problem of its own"),
                    Verdict::Good if answer.file.is_none() && !is_json(&answer.body) => {
                        return Err(unreadable("not JSON"));
                    }
                    _ => return Ok(answer),
                },
                Err(problem) => AppError {
                    source: Some(problem.without_url().into()),
                    ..unreadable("no answer")
                },
            };
            if retries == MOST_RETRIES {
                return Err(problem);
            }
            retries += 1;
            sleep(PAUSE_BEFORE_RETRY).await;
        }
    }

    /// The inner error is one of the network, which may be gone a moment later.
    async fn ask_once(
        &self,
        url: &Url,
        wanted: Wanted,
    ) -> Result<std::result::Result<Answer, reqwest::Error>> {
        let access = self.login.get_access().await?;
        let mut login =
            HeaderValue::from_str(&format!("Bearer {}", access.reveal())).map_err(|_| {
                AppError::new(
                    ErrorCode::LoginRefused,
                    "This is not a whole token. Copy it again.",
                )
            })?;
        login.set_sensitive(true);
        let timeout = match wanted {
            Wanted::Json => TIMEOUT,
            Wanted::File(limits) => limits.timeout,
        };
        let request = self.network.make_client()?.get(url.clone());
        let request = request.header(AUTHORIZATION, login).timeout(timeout);
        let mut response = match request.send().await {
            Ok(response) => response,
            Err(problem) => return Ok(Err(problem)),
        };
        let mut answer = Answer {
            status: response.status().as_u16(),
            headers: response.headers().clone(),
            body: Vec::new(),
            file: None,
        };
        let is_open = response.status().is_success() || response.status().is_redirection();
        if matches!(wanted, Wanted::File(_)) && is_open {
            answer.file = Some(response);
            return Ok(Ok(answer));
        }
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) => answer.body.extend_from_slice(&chunk),
                Ok(None) => return Ok(Ok(answer)),
                Err(problem) => return Ok(Err(problem)),
            }
            if answer.body.len() > LARGEST_ANSWER_BYTES {
                return Err(unreadable("an answer that is too large"));
            }
        }
    }
}

fn judge(answer: &Answer) -> Verdict {
    judge_answer(answer.status, &answer.body)
}

fn is_json(body: &[u8]) -> bool {
    serde_json::from_slice::<serde::de::IgnoredAny>(body).is_ok()
}

/// A header that can't be read is an error: taken as the last page, it would make the rest of the list look removed.
fn find_next(headers: &HeaderMap) -> Result<Option<String>> {
    for link in headers.get_all(LINK) {
        let link = link.to_str().ok().filter(|link| is_whole_link(link));
        let link = link.ok_or_else(|| unreadable("a next page that can't be read"))?;
        if let Some(next) = find_next_page(link) {
            return Ok(Some(next.to_owned()));
        }
    }
    Ok(None)
}

/// Only a number gets into the log. Everything else in an item is text of the course.
fn name_id(item: &Value) -> String {
    let id = item.get("id").and_then(Value::as_u64);
    id.map_or_else(|| "unknown".to_owned(), |id| id.to_string())
}

/// `None` for one that is skipped. The words of the error could quote the item, so the log has only its number.
pub(super) fn read_item<T: DeserializeOwned>(item: Value) -> Option<T> {
    let id = name_id(&item);
    let item = serde_json::from_value(item).ok();
    if item.is_none() {
        tell_skipped(&id);
    }
    item
}

pub(super) fn tell_skipped(id: &str) {
    tracing::warn!(id, "an item from Canvas can't be read and was skipped");
}

pub(super) fn explain_too_long() -> AppError {
    unreadable("a list that takes too long")
}

fn unreadable(reason: &'static str) -> AppError {
    let mut error = AppError::new(
        ErrorCode::Offline,
        "Canvas can't be reached right now. Check the internet connection. If this wifi has a page to sign in, do that first. Your saved data stays.",
    );
    error.context.push(("reason", reason.to_owned()));
    error
}

pub(super) fn explain_blocked() -> AppError {
    let words = "Your school has closed this page in Canvas.";
    AppError::new(ErrorCode::Blocked, words)
}

fn explain_busy() -> AppError {
    let words = "Canvas is busy. The app tries again with the next sync.";
    AppError::new(ErrorCode::CanvasBusy, words)
}

fn explain_login(status: u16) -> AppError {
    if status == 401 {
        let words = "Canvas refused this token. Make a new one in Canvas, then replace it here.";
        AppError::new(ErrorCode::LoginRefused, words)
    } else {
        let words = "Your school doesn't let apps read Canvas. Ask its IT help desk whether students may use access tokens. Everything here that doesn't need Canvas still works.";
        AppError::new(ErrorCode::BlockedBySchool, words)
    }
}
