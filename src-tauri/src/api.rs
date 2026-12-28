//! The one command. The other side of the envelope is `src/web/core/call-api.ts`.
//!
//! In: the raw body, and the headers `X-Method`, `X-Path`, `X-Content-Type` and `X-File-Name`. Everything but a `GET`
//! also carries `X-Request-Id`, a UUID of its own.
//! Out: 4 bytes with the length of the head (big-endian), the head `{ status, content_type }` as JSON, the body.
use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{self, header};
use axum::response::{IntoResponse, Response};
use engine::app::answer;
use engine::core::errors::{AppError, ErrorCode, Result};
use serde_json::{Value, json};
use tauri::State;
use tauri::ipc::{self, InvokeBody};

/// The changes that were already begun. Tauri sends a failed call again by itself, also if only the answer got lost.
#[derive(Default)]
pub struct SeenIds(Mutex<VecDeque<String>>);

// shortcut: only the last 256 changes, enough because Tauri sends again at once, raise it if screens ever do more at a time
const IDS_KEPT: usize = 256;
const UUID_LENGTH: usize = 36;

impl SeenIds {
    /// `false` if this change was already begun.
    fn add(&self, id: &str) -> bool {
        let mut ids = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if ids.iter().any(|known| known == id) {
            return false;
        }
        if ids.len() == IDS_KEPT {
            ids.pop_front();
        }
        ids.push_back(id.to_owned());
        true
    }
}

#[tauri::command]
pub async fn api(
    router: State<'_, Router>,
    seen: State<'_, SeenIds>,
    request: ipc::Request<'_>,
) -> std::result::Result<ipc::Response, String> {
    let unpacked = unpack(&request).and_then(|unpacked| {
        refuse_second_run(&request, &unpacked, &seen)?;
        Ok(unpacked)
    });
    let response = match unpacked {
        Ok(request) => answer(router.inner().clone(), request).await,
        Err(error) => error.into_response(),
    };
    pack(response)
        .await
        .map(ipc::Response::new)
        .map_err(|error| error.to_string())
}

fn refuse_second_run(
    request: &ipc::Request,
    unpacked: &http::Request<Body>,
    seen: &SeenIds,
) -> Result<()> {
    if unpacked.method() == http::Method::GET {
        return Ok(());
    }
    let id = request.headers().get("x-request-id");
    let id = id
        .and_then(|id| id.to_str().ok())
        .filter(|id| id.len() == UUID_LENGTH)
        .ok_or_else(refuse)?;
    if seen.add(id) {
        return Ok(());
    }
    Err(AppError::new(
        ErrorCode::Conflict,
        "This may already have worked. Look before you try again.",
    ))
}

fn refuse() -> AppError {
    AppError::new(
        ErrorCode::BadRequest,
        "The app didn't understand this request.",
    )
}

/// Only what is named here is passed on. No other header of the call reaches a route.
fn unpack(request: &ipc::Request) -> Result<http::Request<Body>> {
    let read = |name| request.headers().get(name);

    let body = match request.body() {
        InvokeBody::Raw(body) => body.clone(),
        // After one failed call Tauri uses `postMessage` until the window is closed. Bytes are a list of numbers there.
        InvokeBody::Json(list) => read_bytes(list).ok_or_else(refuse)?,
    };
    let method = read("x-method").ok_or_else(refuse)?;
    let path = read("x-path")
        .and_then(|path| path.to_str().ok())
        .ok_or_else(refuse)?;
    if !path.starts_with("/api/") {
        return Err(refuse());
    }
    let mut builder = http::Request::builder().method(method.as_bytes()).uri(path);
    // Tauri sets `Content-Type` of the call itself, so the real one has a name of its own.
    if let Some(content_type) = read("x-content-type") {
        builder = builder.header(header::CONTENT_TYPE, content_type);
    }
    if let Some(file_name) = read("x-file-name") {
        builder = builder.header("x-file-name", file_name);
    }
    builder.body(Body::from(body)).map_err(|_| refuse())
}

fn read_bytes(list: &Value) -> Option<Vec<u8>> {
    let read = |number: &Value| u8::try_from(number.as_u64()?).ok();
    list.as_array()?.iter().map(read).collect()
}

async fn pack(response: Response) -> std::result::Result<Vec<u8>, axum::Error> {
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok());
    let head =
        json!({ "status": response.status().as_u16(), "content_type": content_type }).to_string();
    // The head is a number and a media type, far below 4 GB.
    let mut envelope = (head.len() as u32).to_be_bytes().to_vec();
    envelope.extend_from_slice(head.as_bytes());
    envelope.extend_from_slice(&to_bytes(response.into_body(), usize::MAX).await?);
    Ok(envelope)
}
