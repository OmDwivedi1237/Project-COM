//! Only with the made-up platform: no test may let this PC start anything.
use axum::body::Body;
use axum::http::StatusCode;
use engine::app::Parts;
use engine::core::caller::Caller;
use engine::core::errors::AppError;
use engine::core::settings::{START_WITH_WINDOWS, read_setting, save_setting};
use serde_json::json;
use support::make_test_app::{Answer, RunningApp, TestApp, make_test_app, make_test_app_with};
use support::phone::{approve_phone, from_phone};

async fn make_installed_app() -> RunningApp {
    make_test_app_with(TestApp::default(), |parts| parts.is_installed = true).await
}

async fn switch(app: &RunningApp, is_on: bool) -> Answer {
    let body = Some(json!({ "is_on": is_on }));
    app.request("ana", "POST", "/api/settings/autostart", body)
        .await
}

async fn is_shown_as_on(app: &RunningApp) -> bool {
    let settings = app.get("/api/settings").await.json();
    settings["pc"]["starts_with_windows"].as_bool().unwrap()
}

async fn is_wanted(app: &RunningApp) -> bool {
    app.db("ana", |db| read_setting(db, &START_WITH_WINDOWS))
        .await
}

#[tokio::test]
async fn each_start_of_the_installed_app_writes_the_entry_while_the_switch_is_on() {
    let app = make_installed_app().await;
    assert!(!is_shown_as_on(&app).await);
    app.engine.keep_autostart().await;
    app.engine.keep_autostart().await;
    assert_eq!(app.asked.list(), ["set_autostart true"; 2]);
    assert!(is_shown_as_on(&app).await);
}

#[tokio::test]
async fn a_switch_that_is_off_stays_off_at_the_next_start() {
    let app = make_installed_app().await;
    app.engine.keep_autostart().await;
    assert_eq!(switch(&app, false).await.status, StatusCode::OK);
    assert!(!is_shown_as_on(&app).await);
    app.engine.keep_autostart().await;
    assert_eq!(
        app.asked.list(),
        ["set_autostart true", "set_autostart false"]
    );

    assert_eq!(switch(&app, true).await.status, StatusCode::OK);
    assert!(is_shown_as_on(&app).await);
}

#[tokio::test]
async fn an_app_that_is_not_installed_never_touches_the_entry() {
    let app = make_test_app(TestApp::default()).await;
    app.engine.keep_autostart().await;
    for is_on in [true, false] {
        let answer = switch(&app, is_on).await;
        assert_eq!(answer.status, StatusCode::CONFLICT);
        assert!(answer.problem().contains("installed"));
    }
    assert!(!is_shown_as_on(&app).await);
    assert_eq!(app.asked.list(), [""; 0]);
}

#[tokio::test]
async fn an_entry_that_the_task_manager_keeps_off_is_told_and_not_shown_as_on() {
    let app = make_test_app_with(TestApp::default(), |parts| {
        parts.is_installed = true;
        parts.platform.is_autostart_on = Box::new(|| false);
    })
    .await;
    let answer = switch(&app, true).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert!(answer.problem().contains("Task Manager"));
    assert!(!is_shown_as_on(&app).await);
}

#[tokio::test]
async fn a_switch_that_windows_refuses_is_not_saved() {
    let refuse = |parts: &mut Parts| {
        parts.is_installed = true;
        parts.platform.set_autostart = Box::new(|_| Err(AppError::internal("made up")));
    };
    let app = make_test_app_with(TestApp::default(), refuse).await;
    app.engine.keep_autostart().await; // only a line in the log
    let answer = switch(&app, false).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(is_wanted(&app).await);
    app.db("ana", |db| save_setting(db, &START_WITH_WINDOWS, &false))
        .await;
    switch(&app, true).await;
    assert!(!is_wanted(&app).await);
}

#[tokio::test]
async fn only_the_window_hears_where_the_data_is() {
    let app = make_test_app(TestApp::default()).await;
    let pc = &app.get("/api/settings").await.json()["pc"];
    assert_eq!(pc["data_folder"], json!(app.home()));

    approve_phone(&app.engine).await.unwrap();
    let request = from_phone("GET", "/api/settings").body(Body::empty());
    let answer = app.send(Caller::Phone, request.unwrap()).await;
    assert_eq!(answer.json()["pc"], json!(null));
}
