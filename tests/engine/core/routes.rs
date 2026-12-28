use std::sync::mpsc::channel;
use std::time::Duration;

use axum::http::StatusCode;
use engine::core::settings::{SYNC_MINUTES, read_setting};
use serde_json::{Value, json};
use support::make_test_app::{Answer, RunningApp, TestApp, make_test_app, make_test_app_with};
use tokio::time::timeout;

async fn open(app: &RunningApp, target: Value) -> Answer {
    app.request("ana", "POST", "/api/open", Some(target)).await
}

#[tokio::test]
async fn health_shows_the_version_the_last_run_and_the_words_of_failed_jobs() {
    let app = make_test_app(TestApp::default()).await;
    assert_eq!(
        app.get("/api/health").await.json(),
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "last_job_at": null,
            "job_problems": [],
            "phone_problem": null,
            "start_problem": null,
            "backups": [{ "is_second": false, "last_good_at": null, "is_late": false }],
        })
    );

    app.run_due_jobs().await;
    app.move_clock("2026-10-06T12:01:00.75Z");
    app.run_due_jobs().await;
    app.open_raw()
        .execute(
            "INSERT INTO job_run (owner_id, name, last_error) SELECT id, 'made_up', 'Made up. Try again.' FROM owner",
            [],
        )
        .unwrap();

    let answer = app.get("/api/health").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.json()["last_job_at"], "2026-10-06T12:01:00Z");
    assert_eq!(
        answer.json()["job_problems"],
        json!([{ "name": "made_up", "message": "Made up. Try again." }])
    );
}

#[tokio::test]
async fn the_window_is_told_that_it_is_the_window() {
    let app = make_test_app(TestApp::default()).await;
    let answer = app.get("/api/me").await;
    assert_eq!(answer.json(), json!({ "caller": "window" }));
}

#[tokio::test]
async fn an_https_address_opens_in_the_browser_of_the_student_as_it_is() {
    let app = make_test_app(TestApp::default()).await;
    let url = "https://example.com/courses/1?a=b%22c&d=%C3%BC#page-2";
    let answer = open(&app, json!({ "url": url })).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(app.asked.list(), [format!("open_url {url}")]);
}

#[tokio::test]
async fn nothing_but_an_https_address_is_opened() {
    let app = make_test_app(TestApp::default()).await;
    for url in [
        "http://example.com/",
        "file:///C:/Windows/win.ini",
        "javascript:alert(1)",
        "data:text/html,made-up",
        "ms-settings:privacy",
        "C:\\Windows\\win.ini",
        "\\\\example.com\\share",
        "//example.com/",
        "/api/health",
        "example.com",
        "https:",
        "https://",
        "https:///made-up",
        "https:example.com",
        "https://sam@example.com/",
        "https://example.com/\" --made-up=\"",
        "https://example.com/a b",
        "https://example.com/\\",
        "https://example.com/\r\nmade-up",
        "https://example.com/ü",
        " https://example.com/",
        "",
    ] {
        let answer = open(&app, json!({ "url": url })).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{url}");
    }
    for target in [
        json!({ "path": "C:\\" }),
        json!({ "folder": "logs" }),
        json!({ "folder": "..\\data" }),
        json!({ "folder": "C:\\" }),
        json!({ "folder": "backups", "url": "https://example.com/" }),
        json!({}),
    ] {
        let answer = open(&app, target.clone()).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{target}");
    }
    assert_eq!(app.asked.list(), [""; 0]);
}

#[tokio::test]
async fn a_web_address_may_have_2000_bytes_but_not_one_more() {
    let app = make_test_app(TestApp::default()).await;
    let start = "https://example.com/";
    let longest = format!("{start}{}", "a".repeat(2000 - start.len()));
    let answer = open(&app, json!({ "url": format!("{longest}a") })).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(answer.json()["error"]["code"], "bad_request");
    assert!(
        answer.problem().contains("too long"),
        "{}",
        answer.problem()
    );
    assert_eq!(app.asked.list(), [""; 0]);

    let answer = open(&app, json!({ "url": longest })).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(app.asked.list(), [format!("open_url {longest}")]);
}

#[tokio::test]
async fn the_folders_of_backups_and_exports_open_by_name_once_they_are_there() {
    let app = make_test_app(TestApp::default()).await;
    for name in ["backups", "exports"] {
        let missing = open(&app, json!({ "folder": name })).await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND);

        std::fs::create_dir(app.home().join(name)).unwrap();
        let answer = open(&app, json!({ "folder": name })).await;
        assert_eq!(answer.status, StatusCode::OK);
    }
    let expected = ["backups", "exports"]
        .map(|name| format!("open_folder {}", app.home().join(name).display()));
    assert_eq!(app.asked.list(), expected);
}

#[tokio::test]
async fn the_database_is_free_while_windows_opens_something() {
    let (opening, is_opening) = channel();
    let (go_on, may_go_on) = channel();
    let app = make_test_app_with(TestApp::default(), |parts| {
        let both = std::sync::Mutex::new((opening, may_go_on));
        parts.platform.open_url = Box::new(move |_| {
            let (opening, may_go_on) = &*both.lock().unwrap();
            opening.send(()).unwrap();
            may_go_on.recv().unwrap();
            Ok(())
        });
    })
    .await;
    let asking = open(&app, json!({ "url": "https://example.com/" }));
    let reading = async {
        tokio::task::spawn_blocking(move || is_opening.recv_timeout(Duration::from_secs(5)))
            .await
            .unwrap()
            .expect("Windows is asked to open it");
        let read = app.db("ana", |db| read_setting(db, &SYNC_MINUTES));
        let read = timeout(Duration::from_secs(5), read).await;
        go_on.send(()).unwrap();
        read.expect("the lock of the database is not held")
    };
    let (answer, minutes) = tokio::join!(asking, reading);
    assert_eq!((answer.status, minutes), (StatusCode::OK, 60));
}
