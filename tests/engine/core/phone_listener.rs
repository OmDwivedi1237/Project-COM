use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs};
use std::time::Duration;

use axum::body::Body;
use axum::http::StatusCode;
use engine::core::caller::Caller;
use engine::core::settings::{PHONE_ACCESS, save_setting};
use serde_json::{Value, json};
use support::make_test_app::{RunningApp, TestApp, make_test_app, make_test_app_with};
use support::phone::{HOST, LOGIN, approve_phone, from_phone};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

async fn switch(app: &RunningApp, is_on: bool) {
    let body = Some(json!({ "is_on": is_on }));
    let answer = app
        .request("ana", "POST", "/api/settings/phone", body)
        .await;
    assert_eq!(answer.status, StatusCode::OK);
}

async fn read_phone(app: &RunningApp) -> Value {
    app.get("/api/settings").await.json()["phone"].clone()
}

/// One request on a connection that stays open, and what comes back until it ends with `}`.
async fn ask(connection: &mut TcpStream) -> std::io::Result<String> {
    let request =
        format!("GET /api/me HTTP/1.1\r\nHost: {HOST}\r\nTailscale-User-Login: {LOGIN}\r\n\r\n");
    connection.write_all(request.as_bytes()).await?;
    let mut answer = String::new();
    while !answer.ends_with('}') {
        let mut part = [0; 1024];
        let count = connection.read(&mut part).await?;
        if count == 0 {
            break;
        }
        answer.push_str(&String::from_utf8_lossy(&part[..count]));
    }
    Ok(answer)
}

async fn is_reachable(address: SocketAddr) -> bool {
    let connection = timeout(Duration::from_secs(3), TcpStream::connect(address)).await;
    connection.is_ok_and(|result| result.is_ok())
}

#[tokio::test]
async fn it_listens_only_while_phone_access_is_on() {
    let app = make_test_app(TestApp::default()).await;
    app.engine.start_phone_access().await;
    assert_eq!(app.engine.phone_address(), None);
    assert_eq!(read_phone(&app).await["is_on"], false);

    approve_phone(&app.engine).await.unwrap();
    for _ in 0..2 {
        switch(&app, true).await;
        let address = app.engine.phone_address().expect("it listens");
        assert_eq!(read_phone(&app).await["is_on"], true);
        let mut connection = TcpStream::connect(address).await.unwrap();
        let answer = ask(&mut connection).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        assert!(answer.ends_with(r#"{"caller":"phone"}"#), "{answer}");

        switch(&app, false).await;
        assert_eq!(app.engine.phone_address(), None);
        assert!(!is_reachable(address).await);
        // A connection that was already open is no way around the switch.
        let answer = ask(&mut connection).await.unwrap_or_default();
        assert_eq!(answer, "");
    }
}

#[tokio::test]
async fn it_comes_back_with_the_app_if_it_was_on() {
    let app = make_test_app(TestApp::default()).await;
    app.db("ana", |db| save_setting(db, &PHONE_ACCESS, &true))
        .await;
    app.engine.start_phone_access().await;
    let address = app.engine.phone_address().expect("it listens");
    // Switched on again, it stays the same one.
    switch(&app, true).await;
    assert_eq!(app.engine.phone_address(), Some(address));
    switch(&app, false).await;
}

#[tokio::test]
async fn it_answers_this_pc_only_and_not_the_wifi_address() {
    let app = make_test_app(TestApp::default()).await;
    switch(&app, true).await;
    let address = app.engine.phone_address().expect("it listens");
    assert_eq!(address.ip(), Ipv4Addr::LOCALHOST);
    assert!(is_reachable(address).await);

    let others = list_other_addresses();
    if others.is_empty() {
        println!("NOT CHECKED: this PC has no address besides 127.0.0.1");
    }
    for other in others {
        println!("checked one address of this PC in its network");
        assert!(!is_reachable(SocketAddr::new(other.ip(), address.port())).await);
    }
    switch(&app, false).await;
}

/// The addresses of this PC in its networks. Only a name is looked up, nothing is opened for it.
fn list_other_addresses() -> Vec<SocketAddr> {
    let name = std::env::var("COMPUTERNAME").unwrap_or_default();
    let addresses = (name.as_str(), 0).to_socket_addrs();
    let is_other = |address: &SocketAddr| address.is_ipv4() && !address.ip().is_loopback();
    addresses.into_iter().flatten().filter(is_other).collect()
}

#[tokio::test]
async fn a_port_in_use_is_told_and_the_app_goes_on() {
    let other_program = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = other_program.local_addr().unwrap().port();
    let app = make_test_app_with(TestApp::default(), |parts| parts.phone_port = port).await;
    switch(&app, true).await;

    assert_eq!(app.engine.phone_address(), None);
    let health = app.get("/api/health").await.json();
    let problem = health["phone_problem"].as_str().expect("words");
    assert!(problem.contains(&port.to_string()), "{problem}");
    assert_eq!(read_phone(&app).await["is_on"], true);

    drop(other_program);
    switch(&app, false).await;
    assert_eq!(
        app.get("/api/health").await.json()["phone_problem"],
        Value::Null
    );
    switch(&app, true).await;
    assert_eq!(
        app.engine.phone_address().map(|address| address.port()),
        Some(port)
    );
    switch(&app, false).await;
}

#[tokio::test]
async fn a_body_without_a_length_has_the_same_limit() {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    switch(&app, true).await;
    let address = app.engine.phone_address().expect("it listens");
    let mut connection = TcpStream::connect(address).await.unwrap();
    let head = format!(
        "POST /api/test/change HTTP/1.1\r\nHost: {HOST}\r\nTailscale-User-Login: {LOGIN}\r\nOrigin: https://{HOST}\r\n\
         Content-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n"
    );
    let size = 1024 * 1024 + 1;
    let json = r#"{"sync_minutes":30}"#;
    let spaces = " ".repeat(size - json.len());
    let body = format!("{size:x}\r\n{json}{spaces}\r\n0\r\n\r\n");
    connection.write_all(head.as_bytes()).await.unwrap();
    connection.write_all(body.as_bytes()).await.unwrap();
    let mut start = [0; 12];
    connection.read_exact(&mut start).await.unwrap();
    assert_eq!(&start, b"HTTP/1.1 400");
    drop(connection);
    switch(&app, false).await;
}

async fn visit(app: &RunningApp, login: &str) -> StatusCode {
    let mut request = from_phone("GET", "/api/me").body(Body::empty()).unwrap();
    let headers = request.headers_mut();
    headers.insert("tailscale-user-login", login.parse().unwrap());
    app.send(Caller::Phone, request).await.status
}

async fn answer_visit(app: &RunningApp, how: &str, login: &str) -> StatusCode {
    let body = Some(json!({ "login": login, "host": HOST }));
    let path = format!("/api/settings/phone/{how}");
    app.request("ana", "POST", &path, body).await.status
}

#[tokio::test]
async fn a_first_visit_waits_in_settings_until_the_student_allows_it() {
    let app = make_test_app(TestApp::default()).await;
    app.db("ana", |db| save_setting(db, &PHONE_ACCESS, &true))
        .await;
    // Nobody can be allowed who never asked.
    assert_eq!(
        answer_visit(&app, "allow", LOGIN).await,
        StatusCode::NOT_FOUND
    );

    assert_eq!(visit(&app, LOGIN).await, StatusCode::FORBIDDEN);
    assert_eq!(visit(&app, LOGIN).await, StatusCode::FORBIDDEN);
    let sam = json!({ "login": LOGIN, "host": HOST });
    let phone = read_phone(&app).await;
    assert_eq!(phone["approved"], Value::Null);
    assert_eq!(phone["waiting"], json!([sam]));

    assert_eq!(answer_visit(&app, "allow", LOGIN).await, StatusCode::OK);
    assert_eq!(visit(&app, LOGIN).await, StatusCode::OK);
    let phone = read_phone(&app).await;
    assert_eq!(phone["approved"], sam);
    assert_eq!(phone["waiting"], json!([]));

    // Which logins there are is not for the phone.
    let request = from_phone("GET", "/api/settings").body(Body::empty());
    let answer = app.send(Caller::Phone, request.unwrap()).await;
    assert_eq!(answer.json()["phone"], Value::Null);
}

#[tokio::test]
async fn a_refused_login_is_gone_from_settings_and_still_outside() {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    visit(&app, "alex@example.com").await;
    assert_eq!(
        answer_visit(&app, "refuse", "alex@example.com").await,
        StatusCode::OK
    );
    assert_eq!(read_phone(&app).await["waiting"], json!([]));
    assert_eq!(
        answer_visit(&app, "allow", "alex@example.com").await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(visit(&app, "alex@example.com").await, StatusCode::FORBIDDEN);
    assert_eq!(visit(&app, LOGIN).await, StatusCode::OK);
}

#[tokio::test]
async fn only_the_last_visitors_are_kept() {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    for number in 1..=12 {
        visit(&app, &format!("guest-{number}@example.com")).await;
    }
    visit(&app, &format!("{}@example.com", "a".repeat(300))).await;
    let waiting = read_phone(&app).await["waiting"].clone();
    let waiting = waiting.as_array().unwrap();
    assert_eq!(waiting.len(), 5);
    assert_eq!(waiting[0]["login"], "guest-8@example.com");
    assert_eq!(waiting[4]["login"], "guest-12@example.com");
}
