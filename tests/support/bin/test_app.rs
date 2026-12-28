//! The engine with fakes, on a free port of this PC, for Playwright: `test-app --as window|phone`.
//! It needs `STUDY_HOME`, and its first line says where it answers.
//! `POST /test/clock` with a moment as text moves the clock, and lets the jobs look at it as each minute does.
use std::error::Error;
use std::path::{Component, Path};
use std::sync::{Arc, Mutex, PoisonError};

use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Extension, Json, Router};
use engine::app::{Engine, answer};
use engine::core::caller::Caller;
use engine::core::config::read_config;
use engine::core::errors::Result;
use engine::core::log::start_log;
use jiff::Timestamp;
use tokio::net::TcpListener;

const FIRST_MOMENT: &str = "2026-10-06T12:00:00Z";

#[derive(Clone)]
struct TestApp {
    engine: Engine,
    router: Router,
    clock: Arc<Mutex<Timestamp>>,
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn Error>> {
    let caller = read_caller(std::env::args().skip(1).collect())?;
    if std::env::var_os("STUDY_HOME").is_none() {
        return Err("set STUDY_HOME to an empty temporary folder".into());
    }
    let home = read_config(true)?.home;
    start_log(&home)?;

    let clock = Arc::new(Mutex::new(FIRST_MOMENT.parse::<Timestamp>()?));
    let engine_clock = Arc::clone(&clock);
    let engine = Engine::open(&home, move || {
        *engine_clock.lock().unwrap_or_else(PoisonError::into_inner)
    })?;
    engine.tick(engine.now()).await?;

    let app = TestApp {
        router: engine.router(),
        engine,
        clock,
    };
    let router = Router::new()
        .route("/test/clock", post(move_clock))
        .fallback(answer_page_or_route)
        .layer(Extension(caller))
        .with_state(app);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, router).await?;
    Ok(())
}

fn read_caller(args: Vec<String>) -> std::result::Result<Caller, &'static str> {
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--as", "window"] => Ok(Caller::Window),
        ["--as", "phone"] => Ok(Caller::Phone),
        _ => Err("usage: test-app --as window|phone"),
    }
}

async fn move_clock(State(app): State<TestApp>, Json(now): Json<Timestamp>) -> Result<()> {
    *app.clock.lock().unwrap_or_else(PoisonError::into_inner) = now;
    app.engine.tick(now).await
}

// shortcut: reads `dist/` here, 01a Task 7 lets the engine send the web files through `read_asset`
async fn answer_page_or_route(State(app): State<TestApp>, request: Request) -> Response {
    let path = request.uri().path().trim_start_matches('/');
    if path.starts_with("api/") {
        return answer(app.router, request).await;
    }
    let path = Path::new(if path.is_empty() { "index.html" } else { path });
    let media_type = match path.extension().and_then(|ending| ending.to_str()) {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    };
    let is_inside = path
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist");
    match std::fs::read(dist.join(path)) {
        Ok(file) if is_inside => ([(header::CONTENT_TYPE, media_type)], file).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}
