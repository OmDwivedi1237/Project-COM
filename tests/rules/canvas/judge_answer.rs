use rules::canvas::judge_answer::{
    Verdict, choose_wait_s, find_next_page, is_whole_link, judge_answer,
};

#[test]
fn every_status_has_one_meaning() {
    for (status, body, expected) in [
        (200, "[]", Verdict::Good),
        (302, "", Verdict::Redirect),
        (401, "", Verdict::Refused),
        (403, "{\"status\":\"unauthorized\"}", Verdict::Refused),
        (403, "403 Forbidden (Rate Limit Exceeded)", Verdict::Busy),
        (429, "", Verdict::Busy),
        (404, "", Verdict::Missing),
        (400, "", Verdict::Unreadable),
        (500, "", Verdict::Down),
        (503, "Rate limit", Verdict::Down),
    ] {
        let verdict = judge_answer(status, body.as_bytes());
        assert_eq!(verdict, expected, "{status} {body}");
    }
}

#[test]
fn a_wait_is_the_asked_one_within_limits_or_twice_the_last_one_and_there_are_five() {
    let own: Vec<_> = (0..6).map(|past| choose_wait_s(past, None)).collect();
    assert_eq!(own, [Some(2), Some(4), Some(8), Some(16), Some(32), None]);
    for (asked, expected) in [
        ("7", 7),
        (" 7 ", 7),
        ("0", 1),
        ("86400", 60),
        ("99999999999999999999999", 2),
        ("-5", 2),
        ("Tue, 06 Oct 2026 12:00:00 GMT", 2),
    ] {
        assert_eq!(choose_wait_s(0, Some(asked)), Some(expected), "{asked}");
    }
    assert_eq!(choose_wait_s(5, Some("1")), None);
}

#[test]
fn the_next_page_is_found_wherever_it_stands() {
    let next = "https://school.example/api/v1/courses?page=2&per_page=100";
    for link in [
        format!("<{next}>; rel=\"next\""),
        format!(
            "<https://school.example/1>; rel=\"current\",<{next}>; rel=\"next\",<https://school.example/9>; rel=\"last\""
        ),
        format!("<https://school.example/1>; rel=\"first\" , <{next}>;title=\"a\"; REL=Next"),
        format!("<{next}>; rel=\"last next\""),
    ] {
        assert_eq!(find_next_page(&link), Some(next), "{link}");
    }
    let comma = "<https://school.example/a?ids=1,2>; rel=\"next\"";
    assert_eq!(
        find_next_page(comma),
        Some("https://school.example/a?ids=1,2")
    );
    for link in [
        "",
        "<https://school.example/9>; rel=\"last\"",
        "<https://school.example/9>; rel=\"nextish\"",
        "<https://school.example/9; rel=\"next\"",
        "https://school.example/9; rel=\"next\"",
    ] {
        assert_eq!(find_next_page(link), None, "{link}");
    }
}

#[test]
fn a_broken_link_header_is_not_taken_for_the_last_page() {
    for (link, is_whole) in [
        ("", true),
        ("<https://school.example/next>; rel=\"last\"", true),
        (
            "<https://school.example/1>; rel=\"first\", <https://school.example/9; rel=\"next\"",
            false,
        ),
        ("https://school.example/9; rel=\"next\"", false),
        (
            "https://school.example/2>; rel=\"next\", <https://school.example/9>; rel=\"last\"",
            false,
        ),
    ] {
        assert_eq!(is_whole_link(link), is_whole, "{link}");
    }
}
