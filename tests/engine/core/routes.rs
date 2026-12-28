use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use support::make_test_app::make_test_app;

#[tokio::test]
async fn health_shows_the_last_tick_from_the_database() {
    let app = make_test_app();
    assert_eq!(
        app.get("/api/health").await.json(),
        json!({ "last_tick_at": null })
    );

    app.engine
        .tick("2026-10-06T12:00:00Z".parse().unwrap())
        .await
        .unwrap();
    app.engine
        .tick("2026-10-06T12:01:00.75Z".parse().unwrap())
        .await
        .unwrap();

    let answer = app.get("/api/health").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(
        answer.json(),
        json!({ "last_tick_at": "2026-10-06T12:01:00Z" })
    );
}

#[tokio::test]
async fn an_unknown_address_answers_in_the_one_error_shape() {
    let answer = make_test_app().get("/api/nothing").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert_eq!(answer.json()["error"]["code"], "not_found");
}

#[tokio::test]
async fn a_panic_inside_a_transaction_answers_500_and_changes_nothing() {
    let app = make_test_app();
    app.engine
        .tick("2026-10-06T12:00:00Z".parse().unwrap())
        .await
        .unwrap();

    let answer = app.get("/api/test/panic").await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(answer.json()["error"]["code"], "internal");
    assert!(!String::from_utf8_lossy(&answer.body).contains("on purpose"));

    let next = app.get("/api/health").await;
    assert_eq!(
        next.json(),
        json!({ "last_tick_at": "2026-10-06T12:00:00Z" })
    );
}

#[tokio::test]
async fn an_upload_may_be_larger_than_other_requests() {
    let app = make_test_app();
    let send = |path: &str| {
        Request::post(path)
            .header("content-type", "application/octet-stream")
            .header("x-file-name", "slides.bin")
            .body(Body::from(vec![7; 3 * 1024 * 1024]))
            .unwrap()
    };
    let answer = app.request(send("/api/test/upload")).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(
        answer.json()["bytes"].as_array().unwrap().len(),
        3 * 1024 * 1024
    );
}
