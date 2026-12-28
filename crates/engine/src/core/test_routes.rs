//! Addresses that only prove how the window and the engine talk. Never in the installer build.
#[cfg(not(debug_assertions))]
compile_error!("the feature `test-routes` must never be in a release build");

use async_trait::async_trait;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use jiff::Timestamp;
use rules::ids::Id;
use serde::Deserialize;
use serde_json::{Value, json};

use super::caller::Caller;
use super::errors::{AppError, ErrorCode, Result};
use super::http::Input;
use super::jobs::{Job, JobMoment};
use super::owner_db::OwnerDb;
use super::settings::{SYNC_MINUTES, save_setting};
use crate::app::Engine;

/// One yellow dot.
const PICTURE: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\xf2\xc0\x4e\x00\x00\x00\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00\x3b";

/// Always due, so that a test can see from outside that the program still does something.
pub struct TestBeat;

#[async_trait]
impl Job for TestBeat {
    fn name(&self) -> &'static str {
        "test_beat"
    }

    fn title(&self) -> &'static str {
        "The made-up job"
    }

    fn is_due(&self, _db: &OwnerDb, _at: JobMoment) -> Result<bool> {
        Ok(true)
    }

    async fn run(&self, _engine: &Engine, _owner: &Id, _now: Timestamp) -> Result<()> {
        Ok(())
    }
}

pub fn routes() -> Router<Engine> {
    Router::new()
        .route("/api/test/error", get(fail))
        .route(
            "/api/test/picture",
            get(|| async { ([("content-type", "image/gif")], PICTURE) }),
        )
        .route("/api/test/upload", post(show_upload))
        .route("/api/test/change", post(change_something))
        .route("/api/test/panic", get(panic_in_transaction))
}

async fn fail() -> AppError {
    AppError::new(
        ErrorCode::BadRequest,
        "The café is closed. Try again tomorrow.",
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    sync_minutes: u32,
}

async fn change_something(
    State(engine): State<Engine>,
    caller: Caller,
    Input(change): Input<Change>,
) -> Result<()> {
    let save = move |db: &OwnerDb| save_setting(db, &SYNC_MINUTES, &change.sync_minutes);
    engine.with_db(&engine.owner_of(&caller), save).await
}

/// Gives back exactly what arrived, but only the first bytes of a large file.
async fn show_upload(headers: HeaderMap, body: Bytes) -> Json<Value> {
    let read = |name| headers.get(name).and_then(|value| value.to_str().ok());
    Json(json!({
        "content_type": read("content-type"),
        "file_name": read("x-file-name"),
        "size_bytes": body.len(),
        "bytes": body.as_ref().get(..256).unwrap_or(&body),
    }))
}

async fn panic_in_transaction(State(engine): State<Engine>, caller: Caller) -> Result<()> {
    engine
        .with_db(&engine.owner_of(&caller), |db| {
            db.transaction(|| {
                db.run("DELETE FROM job_run WHERE owner_id = :owner_id", json!({}))?;
                panic!("on purpose")
            })
        })
        .await
}
