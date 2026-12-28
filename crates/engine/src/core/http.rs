//! What every request goes through, from the window and from the phone.
use std::any::Any;
use std::time::Instant;

use axum::body::HttpBody;
use axum::extract::{DefaultBodyLimit, FromRequest, FromRequestParts, MatchedPath, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{FromExtractorLayer, Next, from_extractor, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json, Router};
use serde::de::DeserializeOwned;
use tower_http::catch_panic::CatchPanicLayer;

use super::access_guard::guard_phone;
use super::caller::Caller;
use super::errors::{AppError, ErrorCode, Result};
use crate::app::Engine;

const BODY_LIMIT_BYTES: usize = 1024 * 1024;
const UPLOAD_LIMIT_BYTES: usize = 25 * 1024 * 1024;

/// The routes that take a file: more bytes, and from the phone also `application/octet-stream`.
/// Each section adds its own here, written as in its `routes()`.
const UPLOADS: &[&str] = &[
    #[cfg(feature = "test-routes")]
    "/api/test/upload",
];

/// The one of the window in `tauri.conf.json`, with the differences of A9 in SHARED.md.
const PHONE_CSP: HeaderValue = HeaderValue::from_static(
    "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob:; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-src 'none'; manifest-src 'self'; worker-src 'self'; frame-ancestors 'none'",
);

/// The layer that is added last is the first one that a request meets.
pub fn build_router(engine: Engine, routes: Router<Engine>, caller: Caller) -> Router {
    let router = routes
        .method_not_allowed_fallback(refuse_unknown_address)
        .fallback(send_web_file);
    let router = router
        .layer(from_fn(limit_body))
        .layer(from_fn(log_request));
    // Before the log of requests, so that strangers can't fill it.
    let router = match caller {
        Caller::Window => router.layer(Extension(caller)),
        Caller::Phone => router.layer(from_fn_with_state(engine.clone(), guard_phone)),
    };
    let router = router.layer(CatchPanicLayer::custom(answer_panic));
    let router = match caller {
        Caller::Window => router,
        Caller::Phone => router.layer(from_fn(add_phone_headers)),
    };
    router.with_state(engine)
}

fn answer_panic(_panic: Box<dyn Any + Send>) -> Response {
    // The panic itself was already written to the log by `log_panics`.
    AppError::internal("a request panicked").into_response()
}

/// Also on a refusal and after a panic.
async fn add_phone_headers(request: Request, next: Next) -> Response {
    let is_api = request.uri().path().starts_with("/api/");
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_SECURITY_POLICY, PHONE_CSP);
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    if is_api {
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
}

/// The pattern of the route and never the address, which has ids and values in it.
async fn log_request(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().clone();
    let route = request.extensions().get::<MatchedPath>().cloned();
    let response = next.run(request).await;
    tracing::info!(
        method = name_method(&method),
        route = route.as_ref().map_or("none", MatchedPath::as_str),
        status = response.status().as_u16(),
        ms = started.elapsed().as_millis() as u64,
        "request"
    );
    response
}

/// A caller can make up a method, and write into the log by that.
fn name_method(method: &Method) -> &str {
    let is_known = matches!(
        *method,
        Method::GET
            | Method::HEAD
            | Method::POST
            | Method::PUT
            | Method::PATCH
            | Method::DELETE
            | Method::OPTIONS
    );
    if is_known { method.as_str() } else { "other" }
}

pub(super) fn is_upload(request: &Request) -> bool {
    let route = request.extensions().get::<MatchedPath>();
    route.is_some_and(|route| UPLOADS.contains(&route.as_str()))
}

async fn limit_body(mut request: Request, next: Next) -> Result<Response> {
    let limit = if is_upload(&request) {
        UPLOAD_LIMIT_BYTES
    } else {
        BODY_LIMIT_BYTES
    };
    // Refused before it is read, if the size is known.
    if request.body().size_hint().lower() > limit as u64 {
        return Err(refuse_size());
    }
    DefaultBodyLimit::max(limit).apply(&mut request);
    Ok(next.run(request).await)
}

fn refuse_size() -> AppError {
    AppError::new(
        ErrorCode::BadRequest,
        "This is too large for the app. Choose something smaller.",
    )
}

/// `.route("/api/open", post(open_target).layer(pc_only()))`: only the window may call it.
pub fn pc_only() -> FromExtractorLayer<PcOnly, ()> {
    from_extractor()
}

pub struct PcOnly;

impl<S: Sync> FromRequestParts<S> for PcOnly {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self> {
        match Caller::from_request_parts(parts, state).await? {
            Caller::Window => Ok(Self),
            Caller::Phone => Err(AppError::new(
                ErrorCode::Forbidden,
                "This only works in the app on your PC.",
            )),
        }
    }
}

/// The JSON that a route takes. `T` has `#[serde(deny_unknown_fields)]`, so that a wrong name is told.
pub struct Input<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for Input<T> {
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self> {
        match Json::from_request(request, state).await {
            Ok(Json(input)) => Ok(Self(input)),
            Err(error) if error.status() == StatusCode::PAYLOAD_TOO_LARGE => Err(refuse_size()),
            // The words of this error can quote the body, so they are not passed on.
            Err(_) => Err(AppError::new(
                ErrorCode::BadRequest,
                "The app didn't understand this request.",
            )),
        }
    }
}

async fn refuse_unknown_address() -> AppError {
    AppError::new(ErrorCode::NotFound, "The app doesn't know this address.")
}

/// Everything outside `/api/`: a file of the web side, or its one page, which shows the screen of this address.
async fn send_web_file(State(engine): State<Engine>, request: Request) -> Result<Response> {
    let path = request.uri().path();
    let is_read = matches!(*request.method(), Method::GET | Method::HEAD);
    if !is_read || path.starts_with("/api/") {
        return Err(refuse_unknown_address().await);
    }
    let path = match path.trim_matches('/') {
        "" => "index.html",
        path => path,
    };
    if !path.split('/').all(is_plain_name) {
        return Err(refuse_unknown_address().await);
    }
    let read = |path: &str| {
        let file = (engine.services.platform.read_asset)(path)?;
        Some(([(header::CONTENT_TYPE, find_media_type(path))], file).into_response())
    };
    // A file that is gone is not a screen.
    let is_screen = !path.contains('.');
    match read(path).or_else(|| is_screen.then(|| read("index.html"))?) {
        Some(response) => Ok(response),
        None => Err(refuse_unknown_address().await),
    }
}

/// Neither `..` nor a drive, a backslash or a sign written as `%2e`, so that no path leaves the folder.
fn is_plain_name(part: &str) -> bool {
    let is_known = |sign: u8| sign.is_ascii_alphanumeric() || b"-_.".contains(&sign);
    !part.is_empty() && !part.starts_with('.') && part.bytes().all(is_known)
}

fn find_media_type(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("woff2") => "font/woff2",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}
