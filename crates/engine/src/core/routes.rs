use std::any::Any;

use axum::extract::{DefaultBodyLimit, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use tower_http::catch_panic::CatchPanicLayer;
use ts_rs::TS;

use super::errors::{AppError, ErrorCode, Result};
use crate::app::Engine;

const BODY_LIMIT_BYTES: usize = 1024 * 1024;

#[derive(Serialize, TS)]
#[ts(export)]
struct Health {
    last_tick_at: Option<String>,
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
    Ok(Json(Health {
        last_tick_at: engine.read_last_tick().await?,
    }))
}

async fn refuse_unknown_address() -> AppError {
    AppError::new(ErrorCode::NotFound, "The app doesn't know this address.")
}

fn answer_panic(_panic: Box<dyn Any + Send>) -> Response {
    // The panic itself was already written to the log by `log_panics`.
    AppError::internal("a request panicked").into_response()
}
