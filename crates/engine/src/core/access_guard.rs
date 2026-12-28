//! Who may come in by the phone listener. Tailscale Serve adds the login, and removes one that came from outside.
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::caller::Caller;
use super::errors::{AppError, ErrorCode, Result};
use super::http::is_upload;
use super::phone_listener::PhoneState;
use crate::app::Engine;

/// Only on a request that came from the public internet.
const FUNNEL: HeaderName = HeaderName::from_static("tailscale-funnel-request");
const LOGIN: HeaderName = HeaderName::from_static("tailscale-user-login");
/// As long as an email address can be.
const LONGEST_LOGIN_BYTES: usize = 254;

/// Who came, and by which address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct PhoneLogin {
    pub login: String,
    /// The name that Tailscale gave this PC, like `my-pc.tail1234.ts.net`.
    pub host: String,
}

/// Before every request of the phone. What it lets through is `Caller::Phone`, whatever its headers say.
pub async fn guard_phone(
    State(engine): State<Engine>,
    mut request: Request,
    next: Next,
) -> Result<Response> {
    let is_api = request.uri().path().starts_with("/api/");
    // Before the setting is read, so that no switch falls between the two.
    let mut access_change = engine.phone.watch_access();
    let access = engine.read_phone_state().await?;
    if let Err(refusal) = check_request(&engine, &access, &request) {
        return Ok(refusal.answer(&engine, is_api));
    }
    request.extensions_mut().insert(Caller::Phone);
    // A request can take long, for example while its body arrives. It may not go on once the door is closed.
    tokio::select! {
        biased;
        _ = access_change.changed() => Ok(refuse("access changed while it was answered").answer(&engine, is_api)),
        response = next.run(request) => Ok(response),
    }
}

fn check_request(
    engine: &Engine,
    access: &PhoneState,
    request: &Request,
) -> std::result::Result<(), Refusal> {
    if !access.is_on || engine.phone.is_closed() {
        return Err(refuse("phone access is off"));
    }
    let visitor = read_visitor(request.headers())?;
    if access.approved.as_ref() != Some(&visitor) {
        engine.phone.remember(visitor);
        return Err(Refusal {
            reason: "the login or the address is not the approved one",
            message: "This phone isn't allowed yet. On your PC, open Settings in the app and press Allow. Then open this page again.",
        });
    }
    if matches!(*request.method(), Method::GET | Method::HEAD) {
        return Ok(());
    }
    check_change(request, &visitor.host)
}

fn read_visitor(headers: &HeaderMap) -> std::result::Result<PhoneLogin, Refusal> {
    if headers.contains_key(FUNNEL) {
        return Err(refuse("it came from the public internet"));
    }
    let login = read_only(headers, LOGIN)
        .filter(|login| !login.is_empty() && login.len() <= LONGEST_LOGIN_BYTES)
        .filter(|login| !login.contains([' ', '\t']))
        .ok_or_else(|| refuse("no login from Tailscale"))?;
    let host = read_only(headers, header::HOST)
        .filter(|host| is_tailnet_name(host))
        .ok_or_else(|| refuse("the host is no name of Tailscale"))?;
    Ok(PhoneLogin {
        login: login.to_owned(),
        host: host.to_owned(),
    })
}

/// No other website can send one of these: a browser always says where a change comes from.
fn check_change(request: &Request, host: &str) -> std::result::Result<(), Refusal> {
    let headers = request.headers();
    if read_only(headers, header::ORIGIN) != Some(&format!("https://{host}")) {
        return Err(refuse("a change from another website"));
    }
    let content_type = read_only(headers, header::CONTENT_TYPE).unwrap_or_default();
    let media_type = content_type.split(';').next().unwrap_or_default().trim();
    let is_file = media_type.eq_ignore_ascii_case("application/octet-stream");
    if media_type.eq_ignore_ascii_case("application/json") || (is_file && is_upload(request)) {
        return Ok(());
    }
    Err(refuse("the body of a change is not JSON"))
}

/// The value of a header that is there once. Two could mean that somebody added one.
fn read_only(headers: &HeaderMap, name: HeaderName) -> Option<&str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?;
    values.next().is_none().then(|| value.to_str().ok())?
}

/// Never `localhost`, an IP address or a port, by which another website could reach the app through this PC's browser.
pub fn is_tailnet_name(host: &str) -> bool {
    let is_label = |label: &str| {
        let is_known =
            |sign: u8| sign.is_ascii_lowercase() || sign.is_ascii_digit() || sign == b'-';
        !label.is_empty() && label.bytes().all(is_known)
    };
    host.len() <= 253
        && host
            .strip_suffix(".ts.net")
            .is_some_and(|name| name.split('.').all(is_label))
}

struct Refusal {
    /// For the log only.
    reason: &'static str,
    /// For whoever holds the phone.
    message: &'static str,
}

fn refuse(reason: &'static str) -> Refusal {
    Refusal {
        reason,
        message: "The app refused this. Open it on your phone by its own address.",
    }
}

impl Refusal {
    /// A screen reads JSON, and a person who opened a page reads words.
    fn answer(self, engine: &Engine, is_api: bool) -> Response {
        // Once for each reason, or anybody who knocks could fill the disk.
        if engine.phone.is_new_reason(self.reason) {
            tracing::warn!(
                reason = self.reason,
                "the phone listener refused a request, and doesn't log this reason again"
            );
        }
        if is_api {
            AppError::new(ErrorCode::Forbidden, self.message).into_response()
        } else {
            (StatusCode::FORBIDDEN, self.message).into_response()
        }
    }
}
