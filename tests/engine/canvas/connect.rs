use std::io;
use std::net::IpAddr;

use axum::http::StatusCode;
use engine::core::public_fetch::Network;
use engine::core::secret_store::{list_missing_secrets, read_secret};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use serde_json::{Value, json};
use support::fake_canvas::server::{FakeAnswer, allow_only, allow_with_names};
use support::fake_canvas::state::{ALWAYS, FakeCanvas, TOKEN_OF_KIM, TOKEN_OF_SAM};
use support::fakes::TestClock;
use support::fast_time::run_fast;
use support::make_test_app::{Answer, RunningApp, TestApp, make_test_app_with};

use super::fake_canvas::{NOW, start_canvas};
use crate::core::log::ThreadLog;

/// After every "today" on earth at `NOW`.
pub const EXPIRES_ON: &str = "2026-11-05";
const CONNECT: &str = "/api/canvas/connect";

pub async fn make_app_with(network: Network) -> RunningApp {
    let wanted = TestApp {
        now: NOW,
        owners: &["ana", "ben"],
    };
    make_test_app_with(wanted, |parts| {
        parts.network = network;
        // A sync would ask Canvas between the questions that these tests count.
        parts.jobs.retain(|job| job.name() != "canvas_sync");
    })
    .await
}

pub async fn start() -> (RunningApp, FakeCanvas, TestClock) {
    let (canvas, clock) = start_canvas().await;
    let app = make_app_with(allow_only(&[&canvas.server])).await;
    (app, canvas, clock)
}

pub async fn post(app: &RunningApp, owner: &str, path: &str, body: Value) -> Answer {
    app.request(owner, "POST", path, Some(body)).await
}

pub async fn connect(app: &RunningApp, canvas: &FakeCanvas, owner: &str, token: &str) -> Answer {
    let origin = &canvas.server.origin;
    let body = json!({ "address": origin, "token": token, "expires_on": EXPIRES_ON });
    post(app, owner, CONNECT, body).await
}

/// The last line of the entry. Before it stand the address and the last day.
pub async fn read_token(app: &RunningApp, owner: &str) -> Option<String> {
    let entry = app.db(owner, |db| read_secret(db, "canvas_token")).await;
    entry.map(|entry| entry.reveal().lines().last().unwrap().to_owned())
}

pub async fn read_connection(app: &RunningApp, owner: &str) -> Value {
    let info = app.request(owner, "GET", "/api/canvas", None).await;
    info.json()["connection"].clone()
}

pub fn list_summaries(app: &RunningApp) -> Vec<String> {
    let raw = app.open_raw();
    let mut rows = raw
        .prepare("SELECT summary FROM activity ORDER BY rowid")
        .unwrap();
    let rows = rows.query_map([], |row| row.get(0)).unwrap();
    rows.map(Result::unwrap).collect()
}

/// Neither in the database nor in the store of Windows.
async fn expect_nothing_saved(app: &RunningApp) {
    assert_eq!(read_connection(app, "ana").await, Value::Null);
    assert_eq!(read_token(app, "ana").await, None);
    assert_eq!(app.db("ana", list_missing_secrets).await, []);
    assert!(list_summaries(app).is_empty());
}

#[tokio::test]
async fn a_checked_address_and_token_are_saved_and_the_student_is_greeted() {
    let (app, canvas, _) = start().await;
    let origin = canvas.server.origin.clone();
    let typed = json!({ "address": format!(" {origin}/courses ") });
    let address = post(&app, "ana", "/api/canvas/check-address", typed).await;
    let expected = json!({
        "origin": origin,
        "host": "127.0.0.1",
        "token_page": format!("{origin}/profile/settings"),
    });
    assert_eq!(address.json(), expected);
    // The address is looked at without any login.
    assert_eq!(canvas.server.asked()[0].authorization, None);

    let answer = connect(&app, &canvas, "ana", &format!("\n {TOKEN_OF_SAM} \t")).await;
    assert_eq!(answer.json(), json!({ "name": "Sam Example" }));
    assert_eq!(read_token(&app, "ana").await.as_deref(), Some(TOKEN_OF_SAM));
    assert_eq!(
        read_connection(&app, "ana").await,
        json!({ "address": expected, "needs_address": false, "expires_on": EXPIRES_ON,
            "state": "working", "words": "Nothing was read yet", "age": "Nothing was read yet", "is_problem": false, "needs_token": false,
            "is_syncing": false })
    );
    assert_eq!(
        list_summaries(&app),
        ["Connected Canvas at 127.0.0.1. This can't be undone."]
    );

    // The other owner sees nothing of it, and connects their own.
    assert_eq!(read_connection(&app, "ben").await, Value::Null);
    let answer = connect(&app, &canvas, "ben", TOKEN_OF_KIM).await;
    assert_eq!(answer.json(), json!({ "name": "Kim Example" }));
    assert_eq!(read_token(&app, "ana").await.as_deref(), Some(TOKEN_OF_SAM));
}

#[tokio::test]
async fn a_new_token_ends_from_tomorrow_on_and_usually_30_days_from_today() {
    let (app, ..) = start().await;
    let now: Timestamp = NOW.parse().unwrap();
    let today = now.to_zoned(TimeZone::system()).date();
    let info = app.get("/api/canvas").await.json();
    assert_eq!(info["first_expiry"], json!(today + 1.day()));
    assert_eq!(info["usual_expiry"], json!(today + 30.days()));
}

#[tokio::test]
async fn a_second_connection_is_refused_and_the_first_one_stays() {
    let (app, canvas, _) = start().await;
    connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
    let answer = connect(&app, &canvas, "ana", TOKEN_OF_KIM).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert!(answer.problem().contains("Replace token"));
    assert_eq!(read_token(&app, "ana").await.as_deref(), Some(TOKEN_OF_SAM));
}

#[tokio::test]
async fn what_canvas_answers_to_the_token_is_told_by_its_cause_and_nothing_is_saved() {
    let html = || FakeAnswer::status(200, "<html>").with("content-type", "text/html");
    let table = [
        // Not the first question, which is the one about the address.
        ("login_refused", None, "Copy it again"),
        (
            "blocked_by_school",
            Some(FakeAnswer::status(403, "{}")),
            "IT help desk",
        ),
        ("offline", Some(html()), "sign"),
        (
            "canvas_busy",
            Some(FakeAnswer::status(429, "")),
            "Nothing was saved. Try again in a few minutes.",
        ),
    ];
    for (code, trouble, words) in table {
        let (app, canvas, _) = start().await;
        let token = match &trouble {
            None => "made-up-token-nobody-has",
            Some(_) => TOKEN_OF_SAM,
        };
        if let Some(trouble) = trouble {
            let refusal = FakeAnswer::status(401, "{}").with("content-type", "application/json");
            let path = "/api/v1/users/self";
            canvas.server.on(path, [refusal, trouble]);
        }
        let (answer, _) = run_fast(connect(&app, &canvas, "ana", token)).await;
        assert_eq!(answer.json()["error"]["code"], code);
        let problem = answer.problem();
        assert!(problem.contains(words), "{problem}");
        assert!(!problem.contains(token));
        expect_nothing_saved(&app).await;
    }
}

#[tokio::test]
async fn an_address_that_does_not_answer_like_canvas_is_told_by_its_cause() {
    let html = |status| FakeAnswer::status(status, "<html>").with("content-type", "text/html");
    let json = |status| FakeAnswer::status(status, "{}").with("content-type", "application/json");
    let table = [
        (html(404), "wrong_address", "school.instructure.com"),
        (json(404), "wrong_address", "school.instructure.com"),
        (json(200), "wrong_address", "school.instructure.com"),
        (html(200), "offline", "page to sign in"),
        (
            FakeAnswer::redirect("https://made-up.example/login"),
            "offline",
            "page to sign in",
        ),
        (html(511), "offline", "page to sign in"),
        (html(503), "offline", "Try again later"),
    ];
    for (trouble, code, words) in table {
        let (app, canvas, _) = start().await;
        canvas.interfere("/users/self", ALWAYS, trouble);
        let answer = connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
        assert_eq!(answer.json()["error"]["code"], code);
        assert!(answer.problem().contains(words), "{}", answer.problem());
        // The token never went there.
        let asked = canvas.server.asked();
        assert!(asked.iter().all(|asked| asked.authorization.is_none()));
        expect_nothing_saved(&app).await;
    }
}

#[tokio::test]
async fn a_name_that_does_not_exist_is_told_apart_from_a_missing_internet() {
    let missing = || Err(io::ErrorKind::NotFound.into());
    let table = [(true, "wrong_address"), (false, "offline")];
    for (is_online, code) in table {
        let look_up = move |name: &str| match name {
            "instructure.com" if is_online => Ok(vec![IpAddr::from([8, 8, 8, 8])]),
            _ => missing(),
        };
        let app = make_app_with(allow_with_names(&[], look_up)).await;
        let typed = json!({ "address": "schol.instructure.com" });
        let answer = post(&app, "ana", "/api/canvas/check-address", typed).await;
        assert_eq!(answer.json()["error"]["code"], code);
        assert!(answer.problem().contains("schol.instructure.com"));
        // It can be the address too, also when this PC can't tell.
        assert!(answer.problem().to_lowercase().contains("the address"));
    }
}

#[tokio::test]
async fn half_a_token_or_a_day_that_has_passed_is_refused_before_canvas_is_asked() {
    let (app, canvas, _) = start().await;
    let today = NOW.split('T').next().unwrap();
    let table = [
        ("", json!(EXPIRES_ON), "whole token"),
        ("  \n ", json!(EXPIRES_ON), "whole token"),
        ("made-up", json!(EXPIRES_ON), "whole token"),
        ("made-up token of sam", json!(EXPIRES_ON), "whole token"),
        ("mäde-up-token-of-sam", json!(EXPIRES_ON), "whole token"),
        (TOKEN_OF_SAM, Value::Null, "Enter the day"),
        (TOKEN_OF_SAM, json!("2026-10-01"), "after today"),
        // Today itself, which is another day only far from here.
        (TOKEN_OF_SAM, json!(today), "after today"),
    ];
    for (token, expires_on, words) in table {
        let origin = &canvas.server.origin;
        let body = json!({ "address": origin, "token": token, "expires_on": expires_on });
        let answer = post(&app, "ana", CONNECT, body).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
        assert!(answer.problem().contains(words), "{}", answer.problem());
    }
    assert!(canvas.server.asked().is_empty());
    expect_nothing_saved(&app).await;
}

#[tokio::test]
async fn a_database_that_fails_leaves_no_token_behind() {
    let (app, canvas, _) = start().await;
    let trigger = "CREATE TRIGGER fail BEFORE INSERT ON connection
        BEGIN SELECT RAISE(ABORT, 'made up'); END";
    app.open_raw().execute_batch(trigger).unwrap();
    let answer = connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    expect_nothing_saved(&app).await;
}

#[tokio::test]
async fn no_answer_and_no_line_of_the_log_shows_a_token() {
    let log = ThreadLog::start();
    let (app, canvas, _) = start().await;
    let origin = &canvas.server.origin;
    let bodies = [
        // Whole, wrong and broken. The parser would quote what it doesn't expect.
        json!({ "address": origin, "token": TOKEN_OF_SAM, "expires_on": EXPIRES_ON }),
        json!({ "address": origin, "token": TOKEN_OF_SAM, "expires_on": TOKEN_OF_SAM }),
        json!({ "address": TOKEN_OF_SAM, "token": 7, "expires_on": EXPIRES_ON }),
        json!({ TOKEN_OF_SAM: "x" }),
        json!(TOKEN_OF_SAM),
    ];
    for path in [CONNECT, "/api/canvas/token", "/api/canvas/check-address"] {
        for body in &bodies {
            let answer = post(&app, "ana", path, body.clone()).await;
            let text = String::from_utf8(answer.body).unwrap();
            assert!(!text.contains("made-up-token"), "{path}: {text}");
        }
    }
    // Replacing has a body of its own: once Canvas takes the token, and once it refuses it.
    for (token, status) in [
        (TOKEN_OF_SAM, StatusCode::OK),
        ("made-up-token-nobody-has", StatusCode::BAD_GATEWAY),
    ] {
        let body = json!({ "token": token, "expires_on": EXPIRES_ON });
        let answer = post(&app, "ana", "/api/canvas/token", body).await;
        assert_eq!(answer.status, status);
        let text = String::from_utf8(answer.body).unwrap();
        assert!(!text.contains("made-up-token"), "{text}");
    }
    for path in ["/api/canvas", "/api/courses", "/api/health", "/api/backups"] {
        let text = String::from_utf8(app.get(path).await.body).unwrap();
        assert!(!text.contains("made-up-token"), "{path}: {text}");
    }
    drop(app);
    let log = log.read();
    assert!(log.contains("/api/canvas/token"));
    assert!(!log.contains("made-up-token"), "{log}");
}
