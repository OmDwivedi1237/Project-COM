//! What a 401 or 403 means, and that the login never gets to anybody else.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use engine::canvas::client::CanvasClient;
use engine::canvas::login::{CanvasLogin, LoginKind};
use engine::canvas::token_login::TokenLogin;
use engine::core::errors::{AppError, ErrorCode, Result};
use engine::core::public_fetch::Network;
use engine::core::secret::Secret;
use serde_json::{Value, json};
use support::fake_canvas::server::{FakeAnswer, FakeServer, allow_only};
use support::fast_time::run_fast;

use super::client::{LIST, ME, TOKEN, connect, read};
use crate::core::log::ThreadLog;

#[tokio::test]
async fn a_refusal_is_about_this_page_or_about_the_login_and_canvas_is_asked_which() {
    for (page, me, expected) in [
        (403, 200, ErrorCode::Blocked),
        (401, 200, ErrorCode::Blocked),
        (401, 401, ErrorCode::LoginRefused),
        (403, 401, ErrorCode::LoginRefused),
        (403, 403, ErrorCode::BlockedBySchool),
        (401, 403, ErrorCode::BlockedBySchool),
        (403, 500, ErrorCode::Offline),
        (403, 302, ErrorCode::Offline),
    ] {
        let canvas = FakeServer::start().await;
        canvas.on(LIST, [FakeAnswer::status(page, "{}")]);
        canvas.on(ME, [FakeAnswer::status(me, "{}")]);
        let client = connect(&canvas, &[]);
        let error = run_fast(read(&client)).await.0.unwrap_err();
        assert_eq!(error.code, expected, "{page}, then {me}");
    }
}

#[tokio::test]
async fn a_sign_in_page_of_the_wifi_is_no_proof_that_the_login_works() {
    let canvas = FakeServer::start().await;
    canvas.on(LIST, [FakeAnswer::status(403, "{}")]);
    canvas.on(ME, [FakeAnswer::json("<html>Sign in to the wifi</html>")]);
    let error = read(&connect(&canvas, &[])).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Offline);
}

#[tokio::test]
async fn whether_the_login_still_works_is_asked_every_time() {
    let canvas = FakeServer::start().await;
    canvas.on(LIST, [FakeAnswer::status(403, "{}")]);
    canvas.on(ME, [FakeAnswer::json("{}"), FakeAnswer::status(401, "{}")]);
    let client = connect(&canvas, &[]);
    assert_eq!(read(&client).await.unwrap_err().code, ErrorCode::Blocked);
    assert_eq!(
        read(&client).await.unwrap_err().code,
        ErrorCode::LoginRefused
    );
    assert_eq!(canvas.asked_addresses(), [LIST, ME, LIST, ME]);
}

#[tokio::test]
async fn the_question_who_i_am_needs_no_second_question() {
    for (status, expected) in [
        (401, ErrorCode::LoginRefused),
        (403, ErrorCode::BlockedBySchool),
    ] {
        let canvas = FakeServer::start().await;
        canvas.on(ME, [FakeAnswer::status(status, "{}")]);
        let refused = connect(&canvas, &[]).read_one::<Value>(ME).await;
        assert_eq!(refused.unwrap_err().code, expected);
        assert_eq!(canvas.asked().len(), 1);
    }
}

#[tokio::test]
async fn a_list_that_is_not_there_is_turned_off() {
    let canvas = FakeServer::start().await;
    let error = read(&connect(&canvas, &[])).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Blocked);
    assert_eq!(canvas.asked_addresses(), [LIST]);
}

#[tokio::test]
async fn a_login_that_dies_between_two_pages_stops_the_run() {
    let canvas = FakeServer::start().await;
    let next = format!("<{}/page2>; rel=\"next\"", canvas.origin);
    canvas.on(
        LIST,
        [FakeAnswer::json(json!([{ "id": 1 }])).with("link", next)],
    );
    canvas.on("/page2", [FakeAnswer::status(401, "{}")]);
    canvas.on(ME, [FakeAnswer::status(401, "{}")]);
    let error = read(&connect(&canvas, &[])).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::LoginRefused);
}

/// Another way to log in, whose access ends and can be renewed.
#[derive(Default)]
struct RenewedLogin {
    renewed: AtomicUsize,
}

#[async_trait]
impl CanvasLogin for RenewedLogin {
    fn kind(&self) -> LoginKind {
        LoginKind::OfficialLogin
    }

    async fn get_access(&self) -> Result<Secret> {
        let count = self.renewed.load(Ordering::SeqCst);
        Ok(Secret::new(format!("made-up-access-{count}")))
    }

    async fn renew_after_refusal(&self) -> Result<bool> {
        self.renewed.fetch_add(1, Ordering::SeqCst);
        Ok(true)
    }
}

#[tokio::test]
async fn a_login_that_can_be_renewed_gets_one_more_try() {
    let canvas = FakeServer::start().await;
    canvas.on(
        LIST,
        [FakeAnswer::status(401, "{}"), FakeAnswer::json("[]")],
    );
    let login = Arc::new(RenewedLogin::default());
    let client = CanvasClient::new(&canvas.origin, login, allow_only(&[&canvas])).unwrap();
    assert!(read(&client).await.is_ok());
    let asked = canvas.asked().into_iter();
    let sent: Vec<_> = asked.map(|asked| asked.authorization.unwrap()).collect();
    assert_eq!(sent, ["Bearer made-up-access-0", "Bearer made-up-access-1"]);

    canvas.on(LIST, [FakeAnswer::status(401, "{}")]);
    canvas.on(ME, [FakeAnswer::json("{}")]);
    assert_eq!(read(&client).await.unwrap_err().code, ErrorCode::Blocked);
    assert_eq!(canvas.asked_addresses()[2..], [LIST, LIST, ME]);
}

/// Nothing ever comes back from it.
struct StuckLogin;

#[async_trait]
impl CanvasLogin for StuckLogin {
    fn kind(&self) -> LoginKind {
        LoginKind::OfficialLogin
    }

    async fn get_access(&self) -> Result<Secret> {
        std::future::pending().await
    }

    async fn renew_after_refusal(&self) -> Result<bool> {
        Ok(false)
    }
}

#[tokio::test(start_paused = true)]
async fn a_list_that_takes_too_long_ends_as_offline() {
    let network = Network::closed();
    let client = CanvasClient::new("https://school.example", Arc::new(StuckLogin), network);
    let error = read(&client.unwrap()).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Offline);
}

#[tokio::test]
async fn an_address_outside_the_saved_origin_is_refused_and_gets_no_token() {
    let (canvas, other) = (FakeServer::start().await, FakeServer::start().await);
    other.on("/page2", [FakeAnswer::json("[]")]);
    let on_canvas = canvas.origin.trim_start_matches("http://");
    for next in [
        format!("{}/page2", other.origin),
        "https://evil.example/page2".to_owned(),
        "//evil.example/page2".to_owned(),
        format!("https://{on_canvas}/page2"),
        format!("http://sam:made-up@{on_canvas}/page2"),
        format!("http://{on_canvas}@evil.example/page2"),
        "file:///C:/page2".to_owned(),
    ] {
        let link = format!("<{next}>; rel=\"next\"");
        canvas.on(LIST, [FakeAnswer::json("[]").with("link", link)]);
        // The other server could be reached. Only the rule about the origin is in the way.
        let client = connect(&canvas, &[&other]);
        assert_eq!(
            read(&client).await.unwrap_err().code,
            ErrorCode::Offline,
            "{next}"
        );
        assert!(client.read_one::<Value>(&next).await.is_err(), "{next}");
    }
    assert!(other.asked().is_empty());
    assert!(canvas.asked_addresses().iter().all(|asked| asked == LIST));
}

#[tokio::test]
async fn no_error_and_no_log_line_holds_the_token_a_path_or_a_query() {
    let canvas = FakeServer::start().await;
    let path = "/hidden-path/1?hidden=query";
    let client = connect(&canvas, &[]);
    canvas.on(ME, [FakeAnswer::json("{}")]);
    let log = ThreadLog::start();
    let mut errors: Vec<AppError> = Vec::new();
    for answer in [
        FakeAnswer::status(400, "{}"),
        FakeAnswer::status(401, "{}"),
        FakeAnswer::status(404, "{}"),
        FakeAnswer::status(429, ""),
        FakeAnswer::status(500, ""),
        FakeAnswer::silence(),
        FakeAnswer::json("hidden-path"),
        FakeAnswer::redirect("https://evil.example/hidden-path?hidden=query"),
        FakeAnswer::redirect("https://10.0.0.1/hidden-path?hidden=query"),
    ] {
        canvas.on(path, [answer]);
        errors.extend(run_fast(client.read_list::<Value>(path)).await.0.err());
        let limits = engine::core::public_fetch::FetchLimits {
            max_bytes: 1,
            timeout: std::time::Duration::from_secs(5),
        };
        errors.extend(run_fast(client.open_file(path, limits)).await.0.err());
    }
    drop(canvas);
    errors.extend(run_fast(client.read_list::<Value>(path)).await.0.err());
    assert_eq!(errors.len(), 19);
    let mut told = String::new();
    for error in errors {
        told += &format!("{error} {error:?} {}\n", error.describe_cause());
        // This writes the line in the log.
        let _answer = axum::response::IntoResponse::into_response(error);
    }
    told += &format!(
        "{:?}",
        TokenLogin::new(Secret::new(TOKEN)).get_access().await
    );
    told += &log.read();
    for hidden in [TOKEN, "hidden", "Bearer"] {
        assert!(!told.contains(hidden), "{hidden}: {told}");
    }
}

#[tokio::test]
async fn a_token_that_no_header_can_hold_is_refused_and_not_shown() {
    let canvas = FakeServer::start().await;
    let login = Arc::new(TokenLogin::new(Secret::new("made-up\ntoken")));
    let client = CanvasClient::new(&canvas.origin, login, allow_only(&[&canvas])).unwrap();
    let error = read(&client).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::LoginRefused);
    assert!(!format!("{error:?}").contains("made-up"));
    assert!(canvas.asked().is_empty());
}
