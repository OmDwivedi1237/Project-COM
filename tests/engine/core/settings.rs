use engine::core::errors::ErrorCode;
use engine::core::settings::{SYNC_MINUTES, read_setting, save_setting};
use serde_json::json;
use support::make_test_app::{TestApp, make_test_app};

use super::log::read_log_of;

#[tokio::test]
async fn a_setting_saved_by_one_owner_is_invisible_to_another() {
    let app = make_test_app(TestApp {
        now: "2026-10-06T12:00:00Z",
        owners: &["ana", "ben"],
    })
    .await;
    app.db("ana", |db| save_setting(db, &SYNC_MINUTES, &30))
        .await;
    let read = |owner| app.db(owner, |db| read_setting(db, &SYNC_MINUTES));
    assert_eq!(read("ana").await, 30);
    assert_eq!(read("ben").await, 60);
}

#[tokio::test]
async fn a_setting_can_be_changed_again() {
    let app = make_test_app(TestApp::default()).await;
    for minutes in [30, 45] {
        app.db("ana", move |db| save_setting(db, &SYNC_MINUTES, &minutes))
            .await;
        let read = app.db("ana", |db| read_setting(db, &SYNC_MINUTES));
        assert_eq!(read.await, minutes);
    }
}

#[tokio::test]
async fn a_value_that_is_not_allowed_is_refused_and_the_old_one_stays() {
    let app = make_test_app(TestApp::default()).await;
    app.db("ana", |db| save_setting(db, &SYNC_MINUTES, &15))
        .await;
    let error = app
        .try_db("ana", |db| save_setting(db, &SYNC_MINUTES, &14))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::BadRequest);
    assert_eq!(error.describe_cause(), "setting=sync_minutes");
    let read = app.db("ana", |db| read_setting(db, &SYNC_MINUTES));
    assert_eq!(read.await, 15);
}

#[tokio::test]
async fn a_stored_value_that_no_longer_fits_gives_the_default_and_a_line_in_the_log() {
    let app = make_test_app(TestApp::default()).await;
    for stored in ["5", "\"private words\"", "private words"] {
        let (minutes, log) = app
            .db("ana", move |db| {
                let sql = "INSERT OR REPLACE INTO setting (owner_id, key, value)
                    VALUES (:owner_id, 'sync_minutes', :stored)";
                db.run(sql, json!({ "stored": stored }))?;
                let mut minutes = None;
                let log = read_log_of(|| minutes = read_setting(db, &SYNC_MINUTES).ok());
                Ok((minutes, log))
            })
            .await;
        assert_eq!(minutes, Some(60), "{stored}");
        assert!(log.contains("\"setting\":\"sync_minutes\""), "{log}");
        assert!(!log.contains("private"), "{log}");
    }
}
