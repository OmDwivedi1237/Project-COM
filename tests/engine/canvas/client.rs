use std::sync::Arc;
use std::time::Duration;

use engine::canvas::client::{CanvasClient, CanvasList};
use engine::canvas::token_login::TokenLogin;
use engine::core::errors::{ErrorCode, Result};
use engine::core::public_fetch::{FetchLimits, WebStream};
use engine::core::secret::Secret;
use serde::Deserialize;
use serde_json::{Value, json};
use support::fake_canvas::server::{FakeAnswer, FakeServer, allow_only, start_raw_server};
use support::fast_time::run_fast;

use crate::core::log::ThreadLog;

pub const TOKEN: &str = "made-up-token-of-sam";
pub const LIST: &str = "/api/v1/courses?per_page=100";
pub const ME: &str = "/api/v1/users/self";

#[derive(Debug, Deserialize, PartialEq)]
pub struct Item {
    pub id: u64,
    pub name: Option<String>,
}

pub fn connect(server: &FakeServer, others: &[&FakeServer]) -> CanvasClient {
    let login = Arc::new(TokenLogin::new(Secret::new(TOKEN)));
    let servers = [&[server], others].concat();
    CanvasClient::new(&server.origin, login, allow_only(&servers)).unwrap()
}

pub async fn read(client: &CanvasClient) -> Result<CanvasList<Item>> {
    client.read_list(LIST).await
}

fn list_ids(list: &CanvasList<Item>) -> Vec<u64> {
    list.items.iter().map(|item| item.id).collect()
}

fn link_next(server: &FakeServer, address: &str) -> String {
    format!(
        "<{0}{address}>; rel=\"next\", <{0}/last>; rel=\"last\"",
        server.origin
    )
}

const LIMITS: FetchLimits = FetchLimits {
    max_bytes: 1000,
    timeout: Duration::from_secs(20),
};

async fn read_to_end(mut file: WebStream) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(chunk) = file.next_chunk().await? {
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[tokio::test]
async fn a_list_is_read_to_its_last_page_with_get_and_the_token_in_the_header_only() {
    let canvas = FakeServer::start().await;
    let first = FakeAnswer::json(json!([{ "id": 1, "name": "Bio" }, { "id": 2 }]));
    canvas.on(
        LIST,
        [first.with("link", link_next(&canvas, "/page2?a=1,2"))],
    );
    let second = FakeAnswer::json("[]").with("link", link_next(&canvas, "/page3"));
    canvas.on("/page2?a=1,2", [second]);
    canvas.on("/page3", [FakeAnswer::json(json!([{ "id": 3 }]))]);

    let list = read(&connect(&canvas, &[])).await.unwrap();
    assert_eq!(list_ids(&list), [1, 2, 3]);
    assert!(list.is_complete());
    assert_eq!(list.items[0].name.as_deref(), Some("Bio"));
    assert_eq!(canvas.asked_addresses(), [LIST, "/page2?a=1,2", "/page3"]);
    for asked in canvas.asked() {
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.authorization, Some(format!("Bearer {TOKEN}")));
    }
}

#[tokio::test]
async fn two_readers_of_one_connection_ask_one_after_the_other() {
    let canvas = FakeServer::start().await;
    let first = FakeAnswer::json("[]").with("link", link_next(&canvas, "/page2"));
    canvas.on(LIST, [first]);
    canvas.on("/page2", [FakeAnswer::json("[]")]);
    let client = connect(&canvas, &[]);
    let (a, b, c) = tokio::join!(read(&client), read(&client), read(&client));
    assert!(a.is_ok() && b.is_ok() && c.is_ok());
    assert_eq!(canvas.asked().len(), 6);
    assert_eq!(canvas.most_at_once(), 1);
}

#[tokio::test]
async fn a_busy_canvas_is_asked_again_after_the_time_it_names_or_after_our_own() {
    let too_fast = "403 Forbidden (Rate Limit Exceeded)";
    for (busy, at_least_s) in [
        (FakeAnswer::status(429, "").with("retry-after", 7), 7),
        (FakeAnswer::status(429, ""), 2),
        (FakeAnswer::status(403, too_fast), 2),
        (FakeAnswer::status(429, "").with("retry-after", 86_400), 60),
    ] {
        let canvas = FakeServer::start().await;
        canvas.on(LIST, [busy, FakeAnswer::json("[]")]);
        let client = connect(&canvas, &[]);
        let (list, passed) = run_fast(read(&client)).await;
        assert!(list.is_ok());
        assert_eq!(canvas.asked().len(), 2);
        let expected = Duration::from_secs(at_least_s);
        assert!(
            passed >= expected && passed < expected + Duration::from_secs(10),
            "{passed:?}"
        );
    }
}

#[tokio::test]
async fn a_canvas_that_stays_busy_is_left_alone_after_five_waits() {
    let canvas = FakeServer::start().await;
    canvas.on(LIST, [FakeAnswer::status(429, "")]);
    let client = connect(&canvas, &[]);
    let (list, passed) = run_fast(read(&client)).await;
    assert_eq!(list.unwrap_err().code, ErrorCode::CanvasBusy);
    assert_eq!(canvas.asked().len(), 6);
    assert!(
        passed >= Duration::from_secs(2 + 4 + 8 + 16 + 32),
        "{passed:?}"
    );
}

#[tokio::test]
async fn a_problem_of_canvas_is_tried_twice_more_and_then_canvas_is_offline() {
    let down = || FakeAnswer::status(502, "<html>Bad gateway</html>");
    let canvas = FakeServer::start().await;
    canvas.on(LIST, [down(), down(), FakeAnswer::json("[]")]);
    let client = connect(&canvas, &[]);
    assert!(run_fast(read(&client)).await.0.is_ok());
    assert_eq!(canvas.asked().len(), 3);

    canvas.on(LIST, [down()]);
    let error = run_fast(read(&client)).await.0.unwrap_err();
    assert_eq!(error.code, ErrorCode::Offline);
    assert_eq!(canvas.asked().len(), 6);
}

#[tokio::test]
async fn an_answer_that_never_comes_is_given_up_after_30_seconds() {
    let canvas = FakeServer::start().await;
    canvas.on(LIST, [FakeAnswer::silence()]);
    let client = connect(&canvas, &[]);
    let (list, passed) = run_fast(read(&client)).await;
    assert_eq!(list.unwrap_err().code, ErrorCode::Offline);
    assert_eq!(canvas.asked().len(), 3);
    assert!(passed >= Duration::from_secs(90), "{passed:?}");
    assert!(passed < Duration::from_secs(110), "{passed:?}");
}

#[tokio::test]
async fn a_canvas_that_is_not_there_or_hangs_up_is_offline() {
    let canvas = FakeServer::start().await;
    let client = connect(&canvas, &[]);
    drop(canvas);
    let error = run_fast(read(&client)).await.0.unwrap_err();
    assert_eq!(error.code, ErrorCode::Offline);

    let cut = start_raw_server(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\n[]").await;
    let client = connect(&cut, &[]);
    let error = run_fast(read(&client)).await.0.unwrap_err();
    assert_eq!(error.code, ErrorCode::Offline);
}

#[tokio::test]
async fn an_answer_that_is_not_from_canvas_is_offline_and_never_an_empty_list() {
    for strange in [
        FakeAnswer::json("<html>Sign in to the wifi</html>"),
        FakeAnswer::json(""),
        FakeAnswer::json("[{ \"id\": 1 }"),
        FakeAnswer::json("{ \"id\": 1 }"),
        FakeAnswer::json("null"),
        FakeAnswer::redirect("/login"),
        FakeAnswer::redirect("https://wifi.example/sign-in"),
        FakeAnswer::status(400, "{}"),
        // Taken as the last page, they would make the rest of the list look removed.
        FakeAnswer::json("[]").with("link", "</p2?q=\u{e9}>; rel=\"next\"".to_owned()),
        FakeAnswer::json("[]").with("link", "</p2; rel=\"next\"".to_owned()),
        FakeAnswer::json("[]").with("link", "/p2; rel=\"next\"".to_owned()),
    ] {
        let canvas = FakeServer::start().await;
        canvas.on("/login", [FakeAnswer::json("[]")]);
        canvas.on(LIST, [strange.clone()]);
        let error = read(&connect(&canvas, &[])).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::Offline, "{strange:?}");
        assert_eq!(canvas.asked().len(), 1, "{strange:?}");
    }
}

#[tokio::test]
async fn a_bad_item_is_skipped_logged_by_its_id_and_makes_the_list_incomplete() {
    let canvas = FakeServer::start().await;
    let page = json!([
        { "id": 1, "name": "Bio" },
        { "id": 77, "name": { "hidden": "words of a course" } },
        "words of a course",
        { "id": "words of a course" },
        { "id": 4, "name": null, "new_field": [1] },
    ]);
    canvas.on(LIST, [FakeAnswer::json(page)]);
    let log = ThreadLog::start();
    let list = read(&connect(&canvas, &[])).await.unwrap();
    assert_eq!(list_ids(&list), [1, 4]);
    assert_eq!(list.skipped, 3);
    assert!(!list.is_complete());
    let log = log.read();
    assert!(log.contains("77"), "{log}");
    assert!(!log.contains("words of a course"), "{log}");
}

#[tokio::test]
async fn a_list_with_a_page_that_fails_is_no_list() {
    for (second, expected) in [
        (FakeAnswer::status(500, ""), ErrorCode::Offline),
        (FakeAnswer::json("<html>"), ErrorCode::Offline),
        (FakeAnswer::status(429, ""), ErrorCode::CanvasBusy),
        (FakeAnswer::status(404, ""), ErrorCode::Blocked),
    ] {
        let canvas = FakeServer::start().await;
        let first = FakeAnswer::json(json!([{ "id": 1 }]));
        canvas.on(LIST, [first.with("link", link_next(&canvas, "/page2"))]);
        canvas.on("/page2", [second]);
        let client = connect(&canvas, &[]);
        let error = run_fast(read(&client)).await.0.unwrap_err();
        assert_eq!(error.code, expected);
    }
}

#[tokio::test]
async fn a_list_without_an_end_is_given_up() {
    let canvas = FakeServer::start().await;
    let page = FakeAnswer::json("[]").with("link", link_next(&canvas, LIST));
    canvas.on(LIST, [page]);
    let error = read(&connect(&canvas, &[])).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Offline);
    assert_eq!(canvas.asked().len(), 200);
}

#[tokio::test]
async fn one_thing_is_read_or_not_there() {
    let canvas = FakeServer::start().await;
    canvas.on(
        ME,
        [FakeAnswer::json(json!({ "id": 7, "name": "Sam Example" }))],
    );
    let client = connect(&canvas, &[]);
    let me: Item = client.read_one(ME).await.unwrap();
    assert_eq!(me.id, 7);
    let gone = client.read_one::<Value>("/api/v1/files/9").await;
    assert_eq!(gone.unwrap_err().code, ErrorCode::NotFound);
    canvas.on(ME, [FakeAnswer::json(json!({ "name": "Sam Example" }))]);
    let without_id = client.read_one::<Item>(ME).await.unwrap_err();
    assert_eq!(without_id.code, ErrorCode::Offline);
}

#[tokio::test]
async fn a_file_on_another_site_is_fetched_without_the_token() {
    let (canvas, store) = (FakeServer::start().await, FakeServer::start().await);
    canvas.on(
        "/files/1/download",
        [FakeAnswer::redirect("/files/1/ready?key=k")],
    );
    let elsewhere = format!("{}/a.pdf?signature=s", store.origin);
    canvas.on("/files/1/ready?key=k", [FakeAnswer::redirect(elsewhere)]);
    let pdf = FakeAnswer::json("made up").with("content-type", "application/pdf");
    store.on("/a.pdf?signature=s", [pdf]);

    let client = connect(&canvas, &[&store]);
    let file = client.open_file("/files/1/download", LIMITS).await.unwrap();
    assert_eq!(file.content_type.as_deref(), Some("application/pdf"));
    assert_eq!(read_to_end(file).await.unwrap(), b"made up");
    assert!(
        canvas
            .asked()
            .iter()
            .all(|asked| asked.authorization.is_some())
    );
    assert_eq!(store.asked().len(), 1);
    assert_eq!(store.asked()[0].authorization, None);
}

#[tokio::test]
async fn a_file_from_canvas_itself_has_the_same_limits_and_is_never_half_a_file() {
    let canvas = FakeServer::start().await;
    canvas.on("/small", [FakeAnswer::json("x".repeat(1000))]);
    canvas.on("/large", [FakeAnswer::json("x".repeat(1001))]);
    canvas.on("/private", [FakeAnswer::redirect("https://10.0.0.1/a")]);
    canvas.on("/plain", [FakeAnswer::redirect("http://files.example/a")]);
    canvas.on("/round", [FakeAnswer::redirect("/round")]);
    let client = connect(&canvas, &[]);
    let small = client.open_file("/small", LIMITS).await.unwrap();
    assert_eq!(read_to_end(small).await.unwrap().len(), 1000);
    for (path, expected) in [
        ("/large", ErrorCode::TooLarge),
        ("/private", ErrorCode::BadRequest),
        ("/plain", ErrorCode::BadRequest),
        ("/round", ErrorCode::Offline),
        ("/gone", ErrorCode::NotFound),
    ] {
        let refused = client.open_file(path, LIMITS).await;
        assert_eq!(refused.err().expect(path).code, expected, "{path}");
    }

    let cut = start_raw_server(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\nhalf").await;
    let file = connect(&cut, &[]).open_file("/a", LIMITS).await.unwrap();
    assert_eq!(
        read_to_end(file).await.unwrap_err().code,
        ErrorCode::Offline
    );
}
