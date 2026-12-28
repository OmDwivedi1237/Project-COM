//! Addresses that only prove how the window and the engine talk. Never in the installer build.
#[cfg(not(debug_assertions))]
compile_error!("the feature `test-routes` must never be in a release build");

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use super::errors::{AppError, ErrorCode, Result};
use crate::app::Engine;

const UPLOAD_LIMIT_BYTES: usize = 25 * 1024 * 1024;

/// One yellow dot.
const PICTURE: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\xf2\xc0\x4e\x00\x00\x00\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00\x3b";

pub fn routes() -> Router<Engine> {
    let limit = DefaultBodyLimit::max(UPLOAD_LIMIT_BYTES);
    Router::new()
        .route("/api/test/error", get(fail))
        .route(
            "/api/test/picture",
            get(|| async { ([("content-type", "image/gif")], PICTURE) }),
        )
        .route("/api/test/upload", post(show_upload).layer(limit))
        .route("/api/test/panic", get(panic_in_transaction))
}

async fn fail() -> AppError {
    AppError::new(
        ErrorCode::BadRequest,
        "The café is closed. Try again tomorrow.",
    )
}

/// Gives back exactly what arrived.
async fn show_upload(headers: HeaderMap, body: Bytes) -> Json<Value> {
    let read = |name| headers.get(name).and_then(|value| value.to_str().ok());
    Json(json!({
        "content_type": read("content-type"),
        "file_name": read("x-file-name"),
        "bytes": body.as_ref(),
    }))
}

async fn panic_in_transaction(State(engine): State<Engine>) -> Result<()> {
    engine
        .database
        .run(|connection| {
            let transaction = connection.transaction()?;
            transaction.execute("DELETE FROM job_run", [])?;
            panic!("on purpose")
        })
        .await
}
