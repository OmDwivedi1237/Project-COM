use std::io::{Error, ErrorKind};
use std::path::Path;

use axum::body::to_bytes;
use axum::response::IntoResponse;
use engine::core::errors::{AppError, ErrorCode, explain_start_failure};
use serde_json::{Value, json};

#[tokio::test]
async fn every_code_answers_with_its_own_status_and_only_the_words_for_the_student() {
    for (code, status, name) in [
        (ErrorCode::BadRequest, 400, "bad_request"),
        (ErrorCode::NotFound, 404, "not_found"),
        (ErrorCode::Forbidden, 403, "forbidden"),
        (ErrorCode::Conflict, 409, "conflict"),
        (ErrorCode::Offline, 503, "offline"),
        (ErrorCode::LoginRefused, 502, "login_refused"),
        (ErrorCode::Blocked, 502, "blocked"),
        (ErrorCode::BlockedBySchool, 502, "blocked_by_school"),
        (ErrorCode::CanvasBusy, 502, "canvas_busy"),
        (ErrorCode::TooLarge, 413, "too_large"),
        (ErrorCode::Internal, 500, "internal"),
    ] {
        let mut error = AppError::new(code, "Made up. Try again.");
        error.context.push(("step", "a hidden step".into()));
        error.source = Some("a hidden cause".into());

        let response = error.into_response();
        assert_eq!(response.status(), status);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            json!({ "error": { "code": name, "message": "Made up. Try again." } })
        );
    }
}

#[test]
fn a_start_failure_says_what_to_do() {
    let explain = |error: AppError| explain_start_failure(&error, Path::new("D:\\Made up"));

    let full = explain(Error::from(ErrorKind::StorageFull).into());
    assert!(full.contains("disk is full"), "{full}");

    for kind in [ErrorKind::PermissionDenied, ErrorKind::NotFound] {
        let refused = explain(Error::from(kind).into());
        assert!(refused.contains("D:\\Made up"), "{refused}");
    }

    let own_words = AppError::new(ErrorCode::Internal, "The data is from a newer version.");
    assert_eq!(explain(own_words), "The data is from a newer version.");

    let mut own_words = AppError::from(Error::from(ErrorKind::PermissionDenied));
    own_words.message = "Another program uses it.".to_owned();
    assert_eq!(explain(own_words), "Another program uses it.");

    let damaged = rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_NOTADB);
    let damaged = explain(rusqlite::Error::SqliteFailure(damaged, None).into());
    assert!(
        damaged.contains("D:\\Made up\\data, start the app again"),
        "{damaged}"
    );

    let unknown = explain(AppError::internal("a made-up cause"));
    assert!(!unknown.contains("a made-up cause"), "{unknown}");
    assert!(unknown.contains("Start it again"), "{unknown}");
}
