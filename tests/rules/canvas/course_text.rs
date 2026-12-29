use rules::canvas::course_text::{drop_signatures, find_file_ids};

const ORIGIN: &str = "https://school.example";

#[test]
fn file_ids_come_as_numbers_and_only_from_links_on_the_saved_origin() {
    for (link, expected) in [
        ("https://school.example/courses/101/files/55", Some(55)),
        ("https://school.example/files/55/download?x=1", Some(55)),
        ("https://school.example/api/v1/courses/1/files/55", Some(55)),
        (" /courses/101/files/55?wrap=1#top", Some(55)),
        ("/files/55", Some(55)),
        ("/courses/101/files?preview=55", Some(55)),
        (
            "https://school.example/courses/1/files?a=1&amp;preview=55#top",
            Some(55),
        ),
        ("https://evil.example/courses/101/files?preview=55", None),
        ("/courses/101/pages?preview=55", None),
        ("/courses/101/files?preview=55abc", None),
        ("https://evil.example/courses/101/files/55", None),
        ("https://school.example.evil.example/files/55", None),
        ("https://school.example@evil.example/files/55", None),
        ("https://evil.example/?to=/files/55", None),
        ("http://school.example/files/55", None),
        ("//evil.example/files/55", None),
        ("/\\evil.example/files/55", None),
        ("/courses/101/files/55abc", None),
        ("/courses/101/files/..", None),
        ("/courses/101/files/-5", None),
        ("/courses/101/files/99999999999999999999999", None),
        ("/courses/101/files", None),
        ("/courses/101/pages/files", None),
        ("javascript:open('x')", None),
    ] {
        for html in [
            format!("<p>It's <a class=\"file\" href=\"{link}\">ü</a></p>"),
            format!("<img src='{link}'>"),
        ] {
            let found: Vec<_> = find_file_ids(&html, ORIGIN).into_iter().collect();
            assert_eq!(found, Vec::from_iter(expected), "{html}");
        }
    }
    assert!(find_file_ids("The word /files/55 is no link", ORIGIN).is_empty());
}

#[test]
fn a_text_stays_as_it_came_except_for_the_signature_of_its_own_files() {
    for (from, to) in [
        ("/files/5/preview?verifier=aB1", "/files/5/preview?"),
        (
            "https://school.example/files/5?verifier=aB1&amp;wrap=1",
            "https://school.example/files/5?wrap=1",
        ),
        ("/files/5?wrap=1&verifier=aB1#top", "/files/5?wrap=1&#top"),
        ("/files/5?a=1&amp;verifier=aB1&b=2", "/files/5?a=1&amp;b=2"),
    ] {
        assert_eq!(
            drop_signatures(&format!("<a href=\"{from}\">verifier=x</a>"), ORIGIN),
            format!("<a href=\"{to}\">verifier=x</a>")
        );
    }
    for same in [
        "",
        "<script>alert('ü')</script> <P>\r\n5 < 6 & \"7\"</p",
        "<a href=\"https://other.example/files/5?verifier=aB1\">",
        "<a href=\"/files/5?code_verifier=aB1\">",
    ] {
        assert_eq!(drop_signatures(same, ORIGIN), same);
    }
}
