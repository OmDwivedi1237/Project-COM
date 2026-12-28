use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use engine::core::errors::{AppError, ErrorCode, Result};
use engine::core::public_fetch::{FetchLimits, Network, WebStream, open_public_url};
use support::fake_canvas::server::{
    FakeAnswer, FakeServer, allow_only, allow_with_names, start_raw_server,
};

const LIMITS: FetchLimits = FetchLimits {
    max_bytes: 10,
    timeout: Duration::from_secs(20),
};

/// Addresses that lead to this PC, the home network or the inside of a cloud.
const PRIVATE: [&str; 9] = [
    "https://127.0.0.1/a",
    "https://127.1/a",
    "https://2130706433/a",
    "https://[::1]/a",
    "https://[::ffff:10.0.0.1]/a",
    "https://169.254.169.254/latest/meta-data",
    "https://100.64.0.1/a",
    "https://mixed.example/a",
    "https://inside.example/a",
];

fn look_up(host: &str) -> std::io::Result<Vec<IpAddr>> {
    let found: &[&str] = match host {
        "mixed.example" => &["1.1.1.1", "192.168.1.1"],
        "inside.example" => &["fd00::1"],
        "public.example" => &["1.1.1.1", "2606:4700::1111"],
        "nowhere.example" => &[],
        _ => return Err(std::io::ErrorKind::NotFound.into()),
    };
    Ok(found.iter().map(|ip| ip.parse().unwrap()).collect())
}

async fn refuse(network: &Network, address: &str) -> AppError {
    let opened = open_public_url(network, address, LIMITS).await;
    opened
        .err()
        .unwrap_or_else(|| panic!("{address} was opened"))
}

async fn read_to_end(mut stream: WebStream) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next_chunk().await? {
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[tokio::test]
async fn an_address_that_is_not_public_is_refused_directly_and_after_a_redirect() {
    let server = FakeServer::start().await;
    let network = allow_with_names(&[&server], look_up);
    for address in PRIVATE {
        server.on("/start", [FakeAnswer::redirect(address)]);
        for start in [address, &format!("{}/start", server.origin)] {
            let error = refuse(&network, start).await;
            assert_eq!(error.code, ErrorCode::BadRequest, "{address}");
            assert!(error.message.contains("public internet"), "{error}");
            assert!(!error.message.contains("/a"), "{error}");
        }
    }
}

#[tokio::test]
async fn only_plain_https_addresses_are_opened() {
    let server = FakeServer::start().await;
    let network = allow_with_names(&[&server], look_up);
    for address in [
        "http://public.example/a",
        "https://public.example:8443/a",
        "https://sam@public.example/a",
        "https://sam:made-up@public.example/a",
        "ftp://public.example/a",
        "file:///C:/a",
        "webcal://public.example/a",
    ] {
        server.on("/start", [FakeAnswer::redirect(address)]);
        for start in [address, &format!("{}/start", server.origin)] {
            let error = refuse(&network, start).await;
            assert_eq!(error.code, ErrorCode::BadRequest, "{address}");
        }
    }
    assert_eq!(
        refuse(&network, "no address").await.code,
        ErrorCode::BadRequest
    );
}

#[test]
fn a_name_is_looked_up_once_and_the_connection_gets_exactly_what_was_checked() {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let network = Network::for_tests(Vec::new(), move |host| {
        count.fetch_add(1, Ordering::SeqCst);
        look_up(host)
    });
    let found = network.find_public_addresses("public.example").unwrap();
    let found: Vec<_> = found.iter().map(ToString::to_string).collect();
    assert_eq!(found, ["1.1.1.1:443", "[2606:4700::1111]:443"]);
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    for host in ["mixed.example", "inside.example", "nowhere.example", "?"] {
        assert!(network.find_public_addresses(host).is_err(), "{host}");
    }
}

#[tokio::test]
async fn the_test_engine_knows_no_name_and_a_name_that_nobody_knows_is_offline() {
    for network in [Network::closed(), allow_with_names(&[], look_up)] {
        let error = refuse(&network, "https://unknown.example/hidden?hidden=1").await;
        assert_eq!(error.code, ErrorCode::Offline);
        assert!(error.message.contains("unknown.example"), "{error}");
        let told = format!("{error:?} {}", error.describe_cause());
        assert!(!told.contains("hidden"), "{told}");
    }
}

#[tokio::test]
async fn five_redirects_are_followed_and_a_sixth_is_not() {
    let server = FakeServer::start().await;
    for step in 1..6 {
        server.on(
            &format!("/{step}"),
            [FakeAnswer::redirect(format!("/{}", step + 1))],
        );
    }
    let calendar = FakeAnswer::json("made up").with("content-type", "text/calendar");
    server.on("/6", [calendar]);
    let network = allow_only(&[&server]);
    let open = |path: &str| {
        let address = format!("{}{path}", server.origin);
        let network = network.clone();
        async move { open_public_url(&network, &address, LIMITS).await }
    };
    let stream = open("/1").await.unwrap();
    assert_eq!(stream.content_type.as_deref(), Some("text/calendar"));
    assert_eq!(stream.final_host, "127.0.0.1");
    assert_eq!(read_to_end(stream).await.unwrap(), b"made up");

    server.on("/0", [FakeAnswer::redirect("/1")]);
    assert_eq!(open("/0").await.err().unwrap().code, ErrorCode::BadRequest);
    assert!(
        server
            .asked()
            .iter()
            .all(|asked| asked.authorization.is_none())
    );
}

#[tokio::test]
async fn reading_stops_at_the_limit_whether_the_size_was_told_or_not() {
    let server = FakeServer::start().await;
    server.on("/told", [FakeAnswer::json("12345678901")]);
    server.on("/fits", [FakeAnswer::json("1234567890")]);
    let network = allow_only(&[&server]);
    let told = refuse(&network, &format!("{}/told", server.origin)).await;
    assert_eq!(told.code, ErrorCode::TooLarge);
    let fits = open_public_url(&network, &format!("{}/fits", server.origin), LIMITS).await;
    assert_eq!(read_to_end(fits.unwrap()).await.unwrap().len(), 10);

    let untold = start_raw_server(b"HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n12345678901").await;
    let network = allow_only(&[&untold]);
    let stream = open_public_url(&network, &untold.origin, LIMITS).await;
    let error = read_to_end(stream.unwrap()).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::TooLarge);
}

#[tokio::test]
async fn every_other_answer_has_words_that_name_the_host_only() {
    let server = FakeServer::start().await;
    let network = allow_only(&[&server]);
    let address = format!("{}/hidden?hidden=1", server.origin);
    for (answer, expected) in [
        (FakeAnswer::status(404, "hidden"), ErrorCode::NotFound),
        (FakeAnswer::status(410, "hidden"), ErrorCode::NotFound),
        (FakeAnswer::status(403, "hidden"), ErrorCode::Offline),
        (FakeAnswer::status(500, "hidden"), ErrorCode::Offline),
        (FakeAnswer::status(302, "hidden"), ErrorCode::Offline),
    ] {
        server.on("/hidden?hidden=1", [answer]);
        let error = refuse(&network, &address).await;
        assert_eq!(error.code, expected);
        assert!(error.message.contains("127.0.0.1"), "{error}");
        assert!(!format!("{error:?}").contains("hidden"), "{error:?}");
    }
}

#[tokio::test]
async fn all_steps_together_have_one_time_limit() {
    let server = FakeServer::start().await;
    server.on("/start", [FakeAnswer::redirect("/silent")]);
    server.on("/silent", [FakeAnswer::silence()]);
    let limits = FetchLimits {
        timeout: Duration::from_millis(400),
        ..LIMITS
    };
    let start = Instant::now();
    let address = format!("{}/start", server.origin);
    let opened = open_public_url(&allow_only(&[&server]), &address, limits).await;
    assert_eq!(opened.err().unwrap().code, ErrorCode::Offline);
    assert!(start.elapsed() < Duration::from_secs(5));
}
