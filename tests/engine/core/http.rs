use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use engine::core::caller::Caller;
use rusqlite::Connection;
use serde_json::{Value, json};
use support::make_test_app::{RunningApp, TestApp, make_test_app, make_test_app_with};
use support::phone::{approve_phone, from_phone};

use super::log::ThreadLog;

/// Every route, written by hand: `true` means that it only works in the window. A new route is added here, and one
/// for the window only also stands in A2 of SHARED.md.
pub const ROUTES: [(&str, &str, bool); 29] = [
    ("GET", "/api/health", false),
    ("GET", "/api/me", false),
    ("GET", "/api/settings", false),
    ("POST", "/api/open", true),
    ("POST", "/api/settings/phone", true),
    ("POST", "/api/settings/autostart", true),
    ("POST", "/api/settings/phone/allow", true),
    ("POST", "/api/settings/phone/refuse", true),
    ("GET", "/api/backups", true),
    ("POST", "/api/backups/now", true),
    ("POST", "/api/backups/second-folder", true),
    ("POST", "/api/backups/restore", true),
    ("POST", "/api/export", true),
    ("POST", "/api/delete-everything", true),
    ("GET", "/api/canvas", false),
    ("POST", "/api/canvas/sync", false),
    ("POST", "/api/canvas/check-address", true),
    ("POST", "/api/canvas/connect", true),
    ("POST", "/api/canvas/token", true),
    ("GET", "/api/courses", false),
    ("POST", "/api/courses", false),
    ("POST", "/api/courses/read", false),
    ("GET", "/api/courses/followed", false),
    ("POST", "/api/files/{record_id}/save", true),
    // Only with the feature `test-routes`.
    ("GET", "/api/test/error", false),
    ("GET", "/api/test/panic", false),
    ("GET", "/api/test/picture", false),
    ("POST", "/api/test/change", false),
    ("POST", "/api/test/upload", false),
];

const MB: usize = 1024 * 1024;

async fn make_app() -> RunningApp {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    app
}

#[test]
fn the_list_of_routes_in_this_test_is_complete() {
    let mut found = BTreeSet::new();
    read_routes(
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/engine/src")),
        &mut found,
    );
    let listed = ROUTES.map(|(method, path, _)| (method.to_owned(), path.to_owned()));
    assert_eq!(found, BTreeSet::from(listed));
}

/// `.route("/api/me", get(read_me))` in every source file.
fn read_routes(folder: &Path, found: &mut BTreeSet<(String, String)>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            read_routes(&path, found);
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let is_code = |line: &&str| !line.trim_start().starts_with("//");
        let text: String = text.lines().filter(is_code).collect();
        for hidden in [".nest(", ".route_service(", ".nest_service("] {
            assert!(!text.contains(hidden), "{path:?}: {hidden} hides routes");
        }
        for call in text.split(".route(").skip(1) {
            let call = &call[..find_end(call)];
            let address = call.split('"').nth(1).expect("the address as a text");
            let mut methods = vec!["get", "post", "put", "patch", "delete"];
            methods.retain(|method| names(call, method));
            assert!(!methods.is_empty(), "{address}: no method was found");
            found.extend(
                methods
                    .iter()
                    .map(|method| (method.to_uppercase(), address.to_owned())),
            );
        }
    }
}

/// Where the bracket closes that was opened before the text.
fn find_end(text: &str) -> usize {
    let mut depth = 1;
    let end = text.char_indices().find(|(_, sign)| {
        depth += match sign {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        depth == 0
    });
    end.expect("the call ends").0
}

fn names(call: &str, method: &str) -> bool {
    let start = format!("{method}(");
    let mut places = call.match_indices(&start).map(|(at, _)| at);
    places.any(|at| !call[..at].ends_with(|sign: char| sign.is_alphanumeric() || sign == '_'))
}

#[tokio::test]
async fn the_phone_reaches_every_route_but_those_for_the_window() {
    let app = make_app().await;
    let unknown = app.get("/api/surely-unknown").await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    for (method, path, is_pc_only) in ROUTES {
        let request = from_phone(method, path).body(Body::from("{}")).unwrap();
        let answer = app.send(Caller::Phone, request).await;
        let is_refused = answer.status == StatusCode::FORBIDDEN;
        assert_eq!(is_refused, is_pc_only, "{method} {path}: {}", answer.status);
        if is_pc_only {
            assert!(answer.problem().contains("on your PC"), "{path}");
        }

        let as_window = app.request("ana", method, path, Some(json!({}))).await;
        assert_ne!(as_window.status, StatusCode::FORBIDDEN, "{method} {path}");
        // A route may answer 404 itself, as when Canvas isn't connected.
        assert_ne!(as_window.body, unknown.body, "{method} {path}");
    }
    assert_eq!(app.asked.list(), [""; 0]);
}

#[tokio::test]
async fn no_get_changes_the_database() {
    let app = make_app().await;
    app.run_due_jobs().await;
    let raw = app.open_raw();
    // SQLite gives another number as soon as another connection has written anything.
    let read = |raw: &Connection| -> i64 {
        raw.pragma_query_value(None, "data_version", |row| row.get(0))
            .unwrap()
    };
    let before = read(&raw);
    for (_, path, _) in ROUTES.iter().filter(|(method, ..)| *method == "GET") {
        app.get(path).await;
        let request = from_phone("GET", path).body(Body::empty()).unwrap();
        app.send(Caller::Phone, request).await;
        assert_eq!(read(&raw), before, "{path}");
    }
    assert_eq!(app.asked.list(), [""; 0]);

    let body = Some(json!({ "sync_minutes": 30 }));
    app.request("ana", "POST", "/api/test/change", body).await;
    assert_ne!(read(&raw), before, "this test would see a change");
}

#[tokio::test]
async fn a_route_answers_with_the_data_of_its_own_owner() {
    let app = make_test_app(TestApp {
        owners: &["ana", "ben"],
        ..TestApp::default()
    })
    .await;
    let body = Some(json!({ "is_on": false }));
    let path = "/api/settings/phone";
    app.request("ben", "POST", path, body).await;
    let sql = "SELECT count(*) FROM setting WHERE owner_id = :owner_id";
    let count = async |owner| app.db(owner, |db| db.get::<u32>(sql, json!({}))).await;
    assert_eq!((count("ana").await, count("ben").await), (Some(0), Some(1)));
}

#[tokio::test]
async fn an_unknown_address_or_method_answers_in_the_one_error_shape() {
    let app = make_test_app(TestApp::default()).await;
    for (method, path) in [
        ("GET", "/api/nothing"),
        ("GET", "/api/"),
        ("POST", "/api/health"),
        ("GET", "/api/open"),
        ("POST", "/"),
    ] {
        let answer = app.request("ana", method, path, None).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{method} {path}");
        assert_eq!(answer.json()["error"]["code"], "not_found");
    }
}

#[tokio::test]
async fn a_body_that_does_not_fit_is_refused_in_our_words_without_its_content() {
    let app = make_test_app(TestApp::default()).await;
    let log = ThreadLog::start();
    for body in [
        json!({ "sync_minutes": 30, "private": 1 }),
        json!({ "sync_minutes": "private" }),
        json!({}),
        json!("private"),
    ] {
        let answer = app
            .request("ana", "POST", "/api/test/change", Some(body))
            .await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
        assert_eq!(answer.json()["error"]["code"], "bad_request");
        assert!(!answer.problem().contains("private"));
    }
    let request = Request::post("/api/test/change").body(Body::from("{}"));
    let no_type = app.send(Caller::Window, request.unwrap()).await;
    assert_eq!(no_type.json()["error"]["code"], "bad_request");
    assert!(!log.read().contains("private"));
}

/// A valid body of exactly this size.
fn send_json(size_bytes: usize) -> Request<Body> {
    let mut body = r#"{"sync_minutes":30}"#.to_owned();
    body.push_str(&" ".repeat(size_bytes - body.len()));
    let request = Request::post("/api/test/change").header("content-type", "application/json");
    request.body(Body::from(body)).unwrap()
}

fn send_file(size_bytes: usize) -> Request<Body> {
    let request =
        Request::post("/api/test/upload").header("content-type", "application/octet-stream");
    request.body(Body::from(vec![7; size_bytes])).unwrap()
}

#[tokio::test]
async fn a_body_may_have_1_mb_and_an_upload_25_mb_but_not_one_byte_more() {
    let app = make_test_app(TestApp::default()).await;
    for (request, status) in [
        (send_json(MB), 200),
        (send_json(MB + 1), 400),
        (send_file(25 * MB), 200),
        (send_file(25 * MB + 1), 400),
    ] {
        let answer = app.send(Caller::Window, request).await;
        assert_eq!(answer.status, status);
        if status == 400 {
            assert!(answer.problem().contains("too large"));
        }
    }
}

#[tokio::test]
async fn a_panic_inside_a_transaction_answers_500_and_changes_nothing() {
    let app = make_test_app(TestApp::default()).await;
    app.run_due_jobs().await;
    let before = app.get("/api/health").await.json();

    let answer = app.get("/api/test/panic").await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(answer.json()["error"]["code"], "internal");
    assert!(!String::from_utf8_lossy(&answer.body).contains("on purpose"));

    assert_eq!(app.get("/api/health").await.json(), before);
}

#[tokio::test]
async fn the_log_has_the_route_and_never_the_address_with_its_values() {
    let app = make_test_app(TestApp::default()).await;
    let log = ThreadLog::start();
    for path in [
        "/api/me?q=private-1",
        "/api/private-2",
        "/courses/private-3",
    ] {
        app.get(path).await;
    }
    let text = log.read();
    assert!(!text.contains("private"), "{text}");
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let read = |name: &str| -> Vec<_> { lines.iter().map(|line| line[name].clone()).collect() };
    assert_eq!(read("message"), ["request"; 3]);
    assert_eq!(read("method"), ["GET"; 3]);
    assert_eq!(read("route"), ["/api/me", "none", "none"]);
    assert_eq!(read("status"), [200, 404, 200]);
    assert!(read("ms").iter().all(Value::is_u64), "{text}");
}

/// The web side is made up, and every path that it is asked for is written down.
async fn make_app_with_web_files() -> (RunningApp, Arc<Mutex<Vec<String>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let list = Arc::clone(&asked);
    let app = make_test_app_with(TestApp::default(), |parts| {
        parts.platform.read_asset = Box::new(move |path| {
            list.lock().unwrap().push(path.to_owned());
            match path {
                "index.html" => Some(b"<p>made up</p>".to_vec()),
                "assets/index-a_B1.js" => Some(b"1".to_vec()),
                "assets/index.css" => Some(b"p {}".to_vec()),
                _ => None,
            }
        });
    })
    .await;
    (app, asked)
}

#[tokio::test]
async fn everything_outside_api_is_a_web_file_or_a_screen() {
    let (app, _) = make_app_with_web_files().await;
    for (path, content_type) in [
        ("/", "text/html"),
        ("/settings", "text/html"),
        ("/courses/2f0c/", "text/html"),
        ("/assets/index-a_B1.js", "text/javascript"),
        ("/assets/index.css?v=1", "text/css"),
    ] {
        let answer = app.get(path).await;
        assert_eq!(answer.status, StatusCode::OK, "{path}");
        assert_eq!(answer.content_type, content_type, "{path}");
        let is_page = answer.body.starts_with(b"<p>");
        assert_eq!(is_page, content_type == "text/html", "{path}");
    }
    // A file that is gone, for example after an update, is not the page.
    let gone = app.get("/assets/old.js").await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_path_that_leaves_the_folder_of_the_web_files_is_refused() {
    let (app, asked) = make_app_with_web_files().await;
    for path in [
        "/../Cargo.toml",
        "/assets/../../Cargo.toml",
        "/..%2fCargo.toml",
        "/%2e%2e/Cargo.toml",
        "/..%5cCargo.toml",
        "/C:/Windows/win.ini",
        "/C%3A/Windows/win.ini",
        "/assets//index.css",
        "/./index.html",
        "/.env",
    ] {
        let answer = app.get(path).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{path}");
    }
    assert_eq!(*asked.lock().unwrap(), [""; 0]);
}
