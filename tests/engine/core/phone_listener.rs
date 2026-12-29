use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs};
use std::time::Duration;

use axum::body::Body;
use axum::http::StatusCode;
use engine::core::caller::Caller;
use engine::core::settings::{PHONE_ACCESS, SYNC_MINUTES, read_setting, save_setting};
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
async fn it_stays_closed_until_it_really_listens_again() {
    let other_program = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = other_program.local_addr().unwrap().port();
    let app = make_test_app_with(TestApp::default(), |parts| parts.phone_port = port).await;
    approve_phone(&app.engine).await.unwrap();
    switch(&app, false).await;
    switch(&app, true).await; // the port is in use
    assert_eq!(visit(&app, LOGIN).await, StatusCode::FORBIDDEN);

    drop(other_program);
    switch(&app, false).await;
    switch(&app, true).await;
    assert_eq!(visit(&app, LOGIN).await, StatusCode::OK);
    switch(&app, false).await;
}

#[tokio::test]
async fn the_start_of_the_app_opens_nothing_that_was_switched_off_before() {
    let app = make_test_app(TestApp::default()).await;
    app.db("ana", |db| save_setting(db, &PHONE_ACCESS, &true))
        .await;
    app.open_raw()
        .execute_batch(
            "CREATE TRIGGER full BEFORE INSERT ON setting BEGIN SELECT RAISE(ABORT, 'made up'); END",
        )
        .unwrap();
    // The student was faster than the start, and the setting still says "on".
    let body = Some(json!({ "is_on": false }));
    app.request("ana", "POST", "/api/settings/phone", body)
        .await;
    assert_eq!(read_phone(&app).await["is_on"], true);
    app.engine.start_phone_access().await;
    assert_eq!(app.engine.phone_address(), None);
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

const SLOW_BODY: &str = r#"{"sync_minutes":30}"#;

/// A change of the approved phone that is let in, but whose body doesn't come yet.
async fn begin_slow_change(app: &RunningApp) -> TcpStream {
    let address = app.engine.phone_address().expect("it listens");
    let mut connection = TcpStream::connect(address).await.unwrap();
    let head = format!(
        "POST /api/test/change HTTP/1.1\r\nHost: {HOST}\r\nTailscale-User-Login: {LOGIN}\r\nOrigin: https://{HOST}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nExpect: 100-continue\r\n\r\n",
        SLOW_BODY.len()
    );
    connection.write_all(head.as_bytes()).await.unwrap();
    // The route asks for the body, so the guard was passed.
    let mut asked = [0; 25];
    connection.read_exact(&mut asked).await.unwrap();
    assert_eq!(&asked, b"HTTP/1.1 100 Continue\r\n\r\n");
    connection
}

/// The body arrives after all. The connection may be closed by now.
async fn end_slow_change(mut connection: TcpStream) -> String {
    let _ = connection.write_all(SLOW_BODY.as_bytes()).await;
    let mut answer = Vec::new();
    let _ = timeout(Duration::from_secs(1), connection.read_to_end(&mut answer)).await;
    String::from_utf8(answer).unwrap()
}

async fn read_minutes(app: &RunningApp) -> u32 {
    app.db("ana", |db| read_setting(db, &SYNC_MINUTES)).await
}

#[tokio::test]
async fn a_change_that_still_arrives_ends_when_phone_access_goes_off() {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    switch(&app, true).await;
    let connection = begin_slow_change(&app).await;
    let late_body = async {
        while read_phone(&app).await["is_on"] == true {
            tokio::task::yield_now().await;
        }
        end_slow_change(connection).await
    };
    tokio::join!(switch(&app, false), late_body);
    assert_eq!(read_minutes(&app).await, 60);
}

#[tokio::test]
async fn a_change_that_still_arrives_ends_when_its_login_loses_access() {
    let app = make_test_app(TestApp::default()).await;
    switch(&app, true).await;
    // Taken back, or replaced by another one.
    for (how, login) in [("refuse", LOGIN), ("allow", "alex@example.com")] {
        approve_phone(&app.engine).await.unwrap();
        visit(&app, "alex@example.com").await;
        let connection = begin_slow_change(&app).await;
        assert_eq!(answer_visit(&app, how, login).await, StatusCode::OK);
        let answer = end_slow_change(connection).await;
        assert!(answer.starts_with("HTTP/1.1 403"), "{how}: {answer}");
        assert_eq!(read_minutes(&app).await, 60);
    }
    switch(&app, false).await;
}

#[tokio::test]
async fn it_stops_listening_even_if_the_switch_can_not_be_saved() {
    let app = make_test_app(TestApp::default()).await;
    switch(&app, true).await;
    let address = app.engine.phone_address().expect("it listens");
    let raw = app.open_raw();
    raw.execute_batch(
        "CREATE TRIGGER full BEFORE INSERT ON setting BEGIN SELECT RAISE(ABORT, 'made up'); END",
    )
    .unwrap();

    let body = Some(json!({ "is_on": false }));
    let path = "/api/settings/phone";
    let answer = app.request("ana", "POST", path, body).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(app.engine.phone_address(), None);
    assert!(!is_reachable(address).await);
    // Settings still says that it is on, so the status line says what is true.
    let health = app.get("/api/health").await.json();
    let problem = health["phone_problem"].as_str().expect("words");
    assert!(problem.contains("Turn it off again"), "{problem}");

    raw.execute_batch("DROP TRIGGER full").unwrap();
    switch(&app, false).await;
    let health = app.get("/api/health").await.json();
    assert_eq!(health["phone_problem"], Value::Null);
}

#[tokio::test]
async fn a_request_that_begins_while_it_closes_is_refused_even_if_the_switch_can_not_be_saved() {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    switch(&app, true).await;
    let address = app.engine.phone_address().expect("it listens");
    // The connection is busy with half a request, so closing waits for it.
    let mut connection = TcpStream::connect(address).await.unwrap();
    connection
        .write_all(b"GET /api/me HTTP/1.1\r\n")
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let raw = app.open_raw();
    raw.execute_batch(
        "CREATE TRIGGER full BEFORE INSERT ON setting BEGIN SELECT RAISE(ABORT, 'made up'); END",
    )
    .unwrap();

    let body = Some(json!({ "is_on": false }));
    let switch_off = app.request("ana", "POST", "/api/settings/phone", body);
    let late_request = async {
        while app.engine.phone_address().is_some() {
            tokio::task::yield_now().await;
        }
        let rest = format!("Host: {HOST}\r\nTailscale-User-Login: {LOGIN}\r\n\r\n");
        connection.write_all(rest.as_bytes()).await.unwrap();
        let mut start = [0; 12];
        connection.read_exact(&mut start).await.unwrap();
        start
    };
    let (switched, start) = tokio::join!(switch_off, late_request);
    assert_eq!(switched.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(read_phone(&app).await["is_on"], true); // what could not be changed
    assert_eq!(&start, b"HTTP/1.1 403");
    assert_eq!(visit(&app, LOGIN).await, StatusCode::FORBIDDEN);

    // Switched on again, it lets the phone in again.
    raw.execute_batch("DROP TRIGGER full").unwrap();
    switch(&app, true).await;
    assert_eq!(visit(&app, LOGIN).await, StatusCode::OK);
    switch(&app, false).await;
}

async fn visit(app: &RunningApp, login: &str) -> StatusCode {
    visit_at(app, login, HOST).await
}

async fn visit_at(app: &RunningApp, login: &str, host: &str) -> StatusCode {
    let mut request = from_phone("GET", "/api/me").body(Body::empty()).unwrap();
    let headers = request.headers_mut();
    headers.insert("tailscale-user-login", login.parse().unwrap());
    headers.insert("host", host.parse().unwrap());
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

#[tokio::test]
async fn an_allowed_login_can_be_taken_back() {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    assert_eq!(visit(&app, LOGIN).await, StatusCode::OK);

    // Another one that is refused changes nothing for it, nor does the same login at another address.
    answer_visit(&app, "refuse", "alex@example.com").await;
    let elsewhere = json!({ "login": LOGIN, "host": "other-pc.tail0000.ts.net" });
    let path = "/api/settings/phone/refuse";
    app.request("ana", "POST", path, Some(elsewhere)).await;
    assert_eq!(visit(&app, LOGIN).await, StatusCode::OK);

    assert_eq!(answer_visit(&app, "refuse", LOGIN).await, StatusCode::OK);
    assert_eq!(read_phone(&app).await["approved"], Value::Null);
    assert_eq!(visit(&app, LOGIN).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn one_login_takes_one_place_with_the_address_it_used_last() {
    let app = make_test_app(TestApp::default()).await;
    approve_phone(&app.engine).await.unwrap();
    visit(&app, "alex@example.com").await;
    for number in 1..=9 {
        let host = format!("made-up-{number}.tail0000.ts.net");
        visit_at(&app, "guest@example.com", &host).await;
    }
    for blank in ["two words@example.com", "tab\t@example.com"] {
        assert_eq!(visit(&app, blank).await, StatusCode::FORBIDDEN);
    }
    let waiting = json!([
        { "login": "alex@example.com", "host": HOST },
        { "login": "guest@example.com", "host": "made-up-9.tail0000.ts.net" },
    ]);
    assert_eq!(read_phone(&app).await["waiting"], waiting);
}
