use std::any::Any;

use axum::extract::{DefaultBodyLimit, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use jiff::Timestamp;
use serde::Serialize;
use tower_http::catch_panic::CatchPanicLayer;
use ts_rs::TS;

use super::caller::Caller;
use super::errors::{AppError, ErrorCode, Result};
use super::jobs::read_last_run;
use crate::app::Engine;

const BODY_LIMIT_BYTES: usize = 1024 * 1024;

#[derive(Serialize, TS)]
#[ts(export)]
struct Health {
    last_job_at: Option<Timestamp>,
}

pub fn build_router(engine: Engine) -> Router {
    let router = Router::new().route("/api/health", get(read_health));
    #[cfg(feature = "test-routes")]
    let router = router.merge(super::test_routes::routes());
    router
        .fallback(refuse_unknown_address)
        .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES))
        .layer(CatchPanicLayer::custom(answer_panic))
        .with_state(engine)
}

async fn read_health(State(engine): State<Engine>) -> Result<Json<Health>> {
    // shortcut: always the one owner, 01a Task 7 takes the caller from the request
    let owner = engine.owner_of(&Caller::Window);
    let last_job_at = engine.with_db(&owner, read_last_run).await?;
    Ok(Json(Health { last_job_at }))
}

async fn refuse_unknown_address() -> AppError {
    AppError::new(ErrorCode::NotFound, "The app doesn't know this address.")
}

fn answer_panic(_panic: Box<dyn Any + Send>) -> Response {
    // The panic itself was already written to the log by `log_panics`.
    AppError::internal("a request panicked").into_response()
}
