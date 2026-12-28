//! The engine with fakes, on a free port of this PC, for Playwright: `test-app --as window|phone`.
//! It needs `STUDY_HOME`, and its first line says where it answers.
//! `POST /test/clock` with a moment as text moves the clock, and lets the jobs look at it as each minute does.
//! `GET /test/canvas` gives the address of a made-up Canvas. Sam and Kim can log in there.
//! `POST /test/visit` with `{ login, host }` lets somebody knock as a phone does.
use std::error::Error;
use std::io;
use std::net::IpAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, header};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use engine::app::{Engine, Parts, answer};
use engine::core::access_guard::PhoneLogin;
use engine::core::caller::Caller;
use engine::core::config::read_config;
use engine::core::errors::{AppError, Result};
use engine::core::log::start_log;
use jiff::Timestamp;
use serde_json::json;
use support::fake_canvas::server::allow_with_names;
use support::fake_canvas::state::FakeCanvas;
use support::fakes::{TestClock, make_fake_platform, use_mock_secrets};
use support::make_test_app::ANY_PORT;
use support::phone::{HOST, LOGIN, ORIGIN, approve_phone};
use tokio::net::TcpListener;

const FIRST_MOMENT: &str = "2026-10-06T12:00:00Z";

#[derive(Clone)]
struct TestApp {
    engine: Engine,
    router: Router,
    clock: TestClock,
    canvas: Arc<FakeCanvas>,
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn Error>> {
    let caller = read_caller(std::env::args().skip(1).collect())?;
    if std::env::var_os("STUDY_HOME").is_none() {
        return Err("set STUDY_HOME to an empty temporary folder".into());
    }
    let home = read_config(true)?.home;
    use_mock_secrets();
    let clock = TestClock::new(FIRST_MOMENT.parse()?);
    let platform = make_fake_platform().0;
    let mut parts = Parts::new(clock.reader(), platform, ANY_PORT);
    let canvas = Arc::new(FakeCanvas::start(&clock).await);
    // The internet is there, and no school has the name that was typed.
    parts.network = allow_with_names(&[&canvas.server], |name| match name {
        "instructure.com" => Ok(vec![IpAddr::from([8, 8, 8, 8])]),
        _ => Err(io::ErrorKind::NotFound.into()),
    });
    let canvas_address = canvas.server.origin.clone();
    // The switch of the made-up platform. Nothing is written on this PC.
    parts.is_installed = true;
    let engine = Engine::open(&home, parts)?;
    // After the data, because that may first have to delete the old logs.
    start_log(&home)?;
    engine.keep_autostart().await;
    run_due_jobs(&engine).await?;

    let app = TestApp {
        router: engine.router(caller),
        engine: engine.clone(),
        clock,
        canvas,
    };
    let router = Router::new()
        .route("/test/clock", post(move_clock))
        .route("/test/visit", post(knock_as_phone))
        .route(
            "/test/canvas",
            get(async || canvas_address).post(move_essay),
        )
        .fallback(answer_as_engine)
        .with_state(app);
    let router = match caller {
        Caller::Window => router,
        Caller::Phone => {
            approve_phone(&engine).await?;
            router.layer(from_fn(act_as_tailscale))
        }
    };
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
    app.clock.move_to(now);
    run_due_jobs(&app.engine).await
}

/// What a professor does: the essay of BIO 101 is due at another moment.
async fn move_essay(State(app): State<TestApp>, Json(due_at): Json<Timestamp>) {
    app.canvas
        .change(|state| state.course(101).list("assignments")[0]["due_at"] = json!(due_at));
}

/// The answer is that of the guard.
async fn knock_as_phone(State(app): State<TestApp>, Json(visitor): Json<PhoneLogin>) -> Response {
    let request = Request::get("/")
        .header(header::HOST, visitor.host)
        .header("tailscale-user-login", visitor.login)
        .body(Body::empty());
    match request {
        Ok(request) => answer(app.engine.router(Caller::Phone), request).await,
        Err(error) => AppError::internal(error).into_response(),
    }
}

/// Waits for them, so that a test sees what they did.
async fn run_due_jobs(engine: &Engine) -> Result<()> {
    for job in engine.check_jobs().await? {
        job.await.map_err(AppError::internal)?;
    }
    Ok(())
}

async fn answer_as_engine(State(app): State<TestApp>, request: Request) -> Response {
    answer(app.router, request).await
}

/// What Tailscale Serve does: the browser of the test is on the approved phone, at the approved address.
async fn act_as_tailscale(mut request: Request, next: Next) -> Response {
    let headers = request.headers_mut();
    let own_address = headers
        .insert(header::HOST, HeaderValue::from_static(HOST))
        .map(|host| [b"http://", host.as_bytes()].concat());
    headers.insert("tailscale-user-login", HeaderValue::from_static(LOGIN));
    // A change from another website keeps its origin, so that it is refused here too.
    if headers.get(header::ORIGIN).map(HeaderValue::as_bytes) == own_address.as_deref() {
        headers.insert(header::ORIGIN, HeaderValue::from_static(ORIGIN));
    }
    next.run(request).await
}
