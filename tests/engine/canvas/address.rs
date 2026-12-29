use engine::canvas::address::normalize_address;
use engine::core::errors::ErrorCode;
use engine::core::public_fetch::Network;

#[test]
fn a_school_address_becomes_its_origin() {
    for typed in [
        "school.instructure.com",
        "  School.Instructure.com ",
        "https://school.instructure.com",
        "https://school.instructure.com/",
        "https://school.instructure.com:443/courses/101?view=feed#top",
        "school.instructure.com/profile/settings",
    ] {
        let origin = normalize_address(typed, &Network::closed()).expect(typed);
        assert_eq!(origin, "https://school.instructure.com", "{typed}");
    }
}

#[test]
fn anything_that_is_no_public_school_address_is_refused_with_words() {
    for typed in [
        "",
        "   ",
        "http://school.instructure.com",
        "ftp://school.instructure.com",
        "file:///C:/made-up",
        "https://",
        "localhost",
        "localhost:3000",
        "https://localhost./",
        "canvas.localhost",
        "canvas.localhost.",
        "school",
        // Another origin than the one in Canvas's own addresses.
        "school.instructure.com.",
        "127.0.0.1",
        "https://127.1",
        "https://0x7f000001",
        "https://2130706433",
        "https://8.8.8.8",
        "https://[::1]",
        "https://[2606:4700::1111]/",
        "https://sam@school.instructure.com",
        "https://sam:made-up@school.instructure.com",
        "https://school.instructure.com@evil.example",
        "sam@school.instructure.com",
        // Allowed for tests only, and only when the engine is built.
        "http://127.0.0.1:4711",
    ] {
        let error = normalize_address(typed, &Network::closed()).expect_err(typed);
        assert_eq!(error.code, ErrorCode::BadRequest, "{typed}");
        assert!(!error.message.contains("made-up"), "{}", error.message);
        assert!(error.has_own_words());
    }
}

#[test]
fn a_test_can_allow_its_own_server_and_no_other_port() {
    let origins = vec!["http://127.0.0.1:4711".to_owned()];
    let network = Network::for_tests(origins, |_| Ok(Vec::new()));
    let origin = normalize_address("http://127.0.0.1:4711/courses", &network).unwrap();
    assert_eq!(origin, "http://127.0.0.1:4711");
    assert!(normalize_address("http://127.0.0.1:4712", &network).is_err());
    assert!(normalize_address("http://sam@127.0.0.1:4711", &network).is_err());
}
