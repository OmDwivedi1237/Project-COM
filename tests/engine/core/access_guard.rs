//! One test for each row of the guard's table in 01a, Task 7. Each takes a request that is let in, and changes one thing.
use axum::body::Body;
use axum::http::{HeaderValue, Request, StatusCode, header};
use engine::core::caller::Caller;
use engine::core::settings::{PHONE_ACCESS, save_setting};
use serde_json::{Value, json};
use support::make_test_app::{Answer, RunningApp, TestApp, make_test_app};
use support::phone::{HOST, LOGIN, ORIGIN, approve_phone, from_phone};

use super::log::ThreadLog;

async fn make_app() -> RunningApp {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    app
}

fn visit() -> Request<Body> {
    from_phone("GET", "/api/me").body(Body::empty()).unwrap()
}

fn change() -> Request<Body> {
    let body = json!({ "sync_minutes": 30 }).to_string();
    let request = from_phone("POST", "/api/test/change");
    request.body(Body::from(body)).unwrap()
}

/// `None` takes the header away.
fn with(mut request: Request<Body>, name: &'static str, value: Option<&str>) -> Request<Body> {
    match value {
        Some(value) => request.headers_mut().insert(name, value.parse().unwrap()),
        None => request.headers_mut().remove(name),
    };
    request
}

async fn send(app: &RunningApp, request: Request<Body>) -> Answer {
    app.send(Caller::Phone, request).await
}

#[track_caller]
fn assert_refused(answer: &Answer, why: &str) {
    assert_eq!(answer.status, StatusCode::FORBIDDEN, "{why}");
    assert_eq!(answer.json()["error"]["code"], "forbidden", "{why}");
}

async fn read_waiting(app: &RunningApp) -> Value {
    app.get("/api/settings").await.json()["phone"]["waiting"].clone()
}

#[tokio::test]
async fn the_approved_phone_gets_in_and_can_change_something() {
    let app = make_app().await;
    let answer = send(&app, visit()).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.json(), json!({ "caller": "phone" }));

    assert_eq!(send(&app, change()).await.status, StatusCode::OK);
    let with_charset = Some("application/json; charset=utf-8");
    let answer = send(&app, with(change(), "content-type", with_charset)).await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn the_approved_phone_may_ask_for_the_head_of_an_answer_only() {
    let app = make_app().await;
    let head = from_phone("HEAD", "/api/me").body(Body::empty()).unwrap();
    let answer = send(&app, head).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.content_type, "application/json");
    assert!(answer.body.is_empty());
}

#[tokio::test]
async fn a_refused_page_is_plain_words_and_a_refused_route_is_json() {
    let app = make_app().await;
    let page = || from_phone("GET", "/settings").body(Body::empty()).unwrap();
    for (name, value, words) in [
        ("tailscale-user-login", "alex@example.com", "press Allow"),
        ("tailscale-funnel-request", "?1", "The app refused this"),
    ] {
        let answer = send(&app, with(page(), name, Some(value))).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN);
        assert_eq!(answer.content_type, "text/plain; charset=utf-8");
        let text = String::from_utf8(answer.body).unwrap();
        assert!(text.contains(words) && !text.contains('{'), "{text}");

        let answer = send(&app, with(visit(), name, Some(value))).await;
        assert_eq!(answer.content_type, "application/json");
        assert!(answer.problem().contains(words));
    }
}

#[tokio::test]
async fn refused_visitors_can_not_fill_the_log() {
    let app = make_app().await;
    let log = ThreadLog::start();
    for _ in 0..20 {
        assert_refused(&send(&app, with(visit(), "host", None)).await, "no host");
        let stranger = with(visit(), "tailscale-user-login", Some("alex@example.com"));
        assert_refused(&send(&app, stranger).await, "a stranger");
        // Also not by what is checked before a route.
        let large = with(change(), "origin", Some("https://example.com"));
        let large = large.map(|_| Body::from(vec![b' '; 1024 * 1024 + 1]));
        assert_refused(&send(&app, large).await, "a large body of a stranger");
    }
    let text = log.read();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 3, "{text}");
    for line in lines {
        assert_eq!(line["level"], "WARN", "{line}");
        assert!(line["reason"].is_string(), "{line}");
    }
    assert!(!text.contains("example.com"));
}

#[tokio::test]
async fn a_made_up_method_is_not_written_to_the_log() {
    let app = make_app().await;
    let log = ThreadLog::start();
    for method in ["PRIVATE-WORDS", "PUT"] {
        let request = from_phone(method, "/api/me").body(Body::empty()).unwrap();
        send(&app, request).await;
    }
    let text = log.read();
    assert!(!text.contains("PRIVATE"), "{text}");
    assert!(text.contains(r#""method":"other""#), "{text}");
    assert!(text.contains(r#""method":"PUT""#), "{text}");
}

#[tokio::test]
async fn a_public_request_or_one_without_a_login_is_refused() {
    let app = make_app().await;
    for value in ["?1", ""] {
        let public = with(visit(), "tailscale-funnel-request", Some(value));
        assert_refused(&send(&app, public).await, "public");
    }
    let nobody = with(visit(), "tailscale-user-login", None);
    assert_refused(&send(&app, nobody).await, "no login");
    let empty = with(visit(), "tailscale-user-login", Some(""));
    assert_refused(&send(&app, empty).await, "an empty login");

    let mut two = visit();
    let other = HeaderValue::from_static("alex@example.com");
    two.headers_mut().append("tailscale-user-login", other);
    assert_refused(&send(&app, two).await, "two logins");
    assert_eq!(read_waiting(&app).await, json!([]));
}

#[tokio::test]
async fn any_host_but_the_approved_name_is_refused() {
    let app = make_app().await;
    for host in [
        "localhost",
        "localhost:8787",
        "127.0.0.1",
        "127.0.0.1:8787",
        "[::1]",
        "100.101.102.103",
        "example.com",
        "made-up-pc.tail0000.ts.net.example.com",
        "made-up-pc.tail0000.ts.net:8787",
        "other-pc.tail0000.ts.net",
        ".ts.net",
        "",
    ] {
        let answer = send(&app, with(visit(), "host", Some(host))).await;
        assert_refused(&answer, host);
    }
    assert_refused(&send(&app, with(visit(), "host", None)).await, "no host");
    let mut two = visit();
    let other = HeaderValue::from_static("localhost");
    two.headers_mut().append(header::HOST, other);
    assert_refused(&send(&app, two).await, "two hosts");

    // Only a name of Tailscale can ever be allowed.
    let known = json!([{ "login": LOGIN, "host": "other-pc.tail0000.ts.net" }]);
    assert_eq!(read_waiting(&app).await, known);
}

#[tokio::test]
async fn another_login_is_refused_and_waits_for_the_student() {
    let app = make_app().await;
    for login in ["alex@example.com", "sam@example.com.example.org"] {
        let answer = send(&app, with(visit(), "tailscale-user-login", Some(login))).await;
        assert_refused(&answer, login);
        assert!(answer.problem().contains("Allow"), "{}", answer.problem());
        assert!(!answer.problem().contains(LOGIN));
    }
    let waiting = json!([
        { "login": "alex@example.com", "host": HOST },
        { "login": "sam@example.com.example.org", "host": HOST },
    ]);
    assert_eq!(read_waiting(&app).await, waiting);
}

#[tokio::test]
async fn a_change_needs_the_origin_of_the_app_itself() {
    let app = make_app().await;
    for origin in [
        None,
        Some("null"),
        Some("https://example.com"),
        Some("http://made-up-pc.tail0000.ts.net"),
        Some("https://made-up-pc.tail0000.ts.net:8443"),
        Some("https://made-up-pc.tail0000.ts.net.example.com"),
        Some("http://localhost:8787"),
    ] {
        for method in ["POST", "PUT", "PATCH", "DELETE", "OPTIONS", "MADEUP"] {
            let mut request = with(change(), "origin", origin);
            *request.method_mut() = method.parse().unwrap();
            let answer = send(&app, request).await;
            assert_refused(&answer, &format!("{method} {origin:?}"));
        }
    }
    let mut two = change();
    let other = HeaderValue::from_static("https://example.com");
    two.headers_mut().append(header::ORIGIN, other);
    assert_refused(&send(&app, two).await, "two origins");
}

#[tokio::test]
async fn a_change_is_json_and_a_file_only_goes_to_an_upload_route() {
    let app = make_app().await;
    for content_type in [
        None,
        Some("text/plain"),
        Some("application/x-www-form-urlencoded"),
        Some("multipart/form-data; boundary=a"),
        Some("application/octet-stream"),
        Some("text/plain; application/json"),
    ] {
        let answer = send(&app, with(change(), "content-type", content_type)).await;
        assert_refused(&answer, &format!("{content_type:?}"));
    }
    let upload = |content_type| {
        let request = from_phone("POST", "/api/test/upload");
        let request = request.body(Body::from("made up")).unwrap();
        with(request, "content-type", Some(content_type))
    };
    let answer = send(&app, upload("application/octet-stream")).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_refused(&send(&app, upload("text/plain")).await, "text");
    let foreign = with(
        upload("application/octet-stream"),
        "origin",
        Some("https://example.com"),
    );
    assert_refused(&send(&app, foreign).await, "a file from another website");
}

#[tokio::test]
async fn nobody_gets_in_while_phone_access_is_off() {
    let app = make_app().await;
    app.db("ana", |db| save_setting(db, &PHONE_ACCESS, &false))
        .await;
    assert_refused(&send(&app, visit()).await, "off");
    assert_refused(&send(&app, change()).await, "off");
}

#[tokio::test]
async fn no_header_can_claim_to_be_the_window() {
    let app = make_app().await;
    let mut request = visit();
    for name in ["caller", "x-caller", "x-forwarded-user", "x-request-id"] {
        request = with(request, name, Some("window"));
    }
    let answer = send(&app, request).await;
    assert_eq!(answer.json(), json!({ "caller": "phone" }));

    let body = json!({ "folder": "backups" }).to_string();
    let request = from_phone("POST", "/api/open").header("caller", "window");
    let answer = send(&app, request.body(Body::from(body)).unwrap()).await;
    assert_refused(&answer, "the window only");
}

#[tokio::test]
async fn every_answer_to_the_phone_carries_the_safety_headers() {
    let app = make_app().await;
    let get = |path| from_phone("GET", path).body(Body::empty()).unwrap();
    for (request, status) in [
        (visit(), 200),
        (get("/api/nothing"), 404),
        (get("/api/test/panic"), 500),
        (with(visit(), "host", Some("localhost")), 403),
        (get("/nothing.js"), 404),
    ] {
        let is_api = request.uri().path().starts_with("/api/");
        let answer = send(&app, request).await;
        assert_eq!(answer.status, status);
        let read = |name: &str| {
            answer
                .headers
                .get(name)
                .map(|value| value.to_str().unwrap())
        };
        assert_eq!(read("x-content-type-options"), Some("nosniff"));
        assert_eq!(read("referrer-policy"), Some("no-referrer"));
        assert_eq!(read("cache-control"), is_api.then_some("no-store"));
        assert_eq!(read("content-security-policy"), Some(&*make_phone_csp()));
    }
}

/// The one of the window, with the three differences of A9 in SHARED.md.
fn make_phone_csp() -> String {
    let config = include_str!("../../../src-tauri/tauri.conf.json");
    let config: Value = serde_json::from_str(config).unwrap();
    let of_window = config["app"]["security"]["csp"].as_str().unwrap();
    let own_address = "connect-src ipc: http://ipc.localhost";
    assert!(of_window.contains(own_address));
    let same = of_window.replace(own_address, "connect-src 'self'");
    format!("{same}; manifest-src 'self'; worker-src 'self'; frame-ancestors 'none'")
}

#[test]
fn the_test_phone_uses_the_address_that_it_asks_for() {
    assert_eq!(ORIGIN, format!("https://{HOST}"));
}
