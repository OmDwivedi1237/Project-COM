use std::time::Duration;

use engine::canvas::canvas_source::{CourseState, ReadResult};
use engine::canvas::login::LoginKind;
use engine::canvas::map_records::CourseInput;
use engine::core::errors::ErrorCode;
use engine::core::public_fetch::FetchLimits;
use rules::sources::records::RecordKind;
use serde_json::{Value, json};
use support::describe_for_each_login;
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::ALWAYS;

use super::fake_canvas::{NOW, read, start_canvas, unwrap};
use super::read_records::KINDS;
use crate::core::log::ThreadLog;

describe_for_each_login! {
    async fn courses_come_with_their_term_and_a_closed_one_is_marked(login: LoginKind) {
        let (canvas, _) = start_canvas().await;
        let source = canvas.connect(login);
        let active = source.list_courses(CourseState::Active).await.unwrap();
        assert!(active.is_complete());
        let art = CourseInput {
            external_id: "102".into(),
            is_closed: false,
            name: Some("ART 102 Made-up course".into()),
            code: Some("ART 102".into()),
            term_name: Some("Fall 2026".into()),
            term_starts_at: Some("2026-08-24T06:00:00Z".parse().unwrap()),
            term_ends_at: Some("2026-12-18T07:00:00Z".parse().unwrap()),
            time_zone: Some("America/Denver".into()),
            is_student: Some(true),
            syllabus_html: None,
        };
        let closed = CourseInput {
            external_id: "103".into(),
            is_closed: true,
            ..CourseInput::default()
        };
        assert_eq!(active.items[1..], [art, closed]);
        let old = source.list_courses(CourseState::Completed).await.unwrap();
        let ids: Vec<_> = old.items.iter().map(|it| it.external_id.as_str()).collect();
        assert_eq!(ids, ["90"]);
    }
}

#[tokio::test]
async fn without_a_role_the_app_does_not_say_that_the_user_is_no_student() {
    let (canvas, _) = start_canvas().await;
    canvas.change(|state| state.course(102).info["enrollments"] = json!([]));
    let source = canvas.connect(LoginKind::Token);
    let active = source.list_courses(CourseState::Active).await.unwrap();
    assert_eq!(active.items[1].is_student, None);
}

#[tokio::test]
async fn nothing_is_asked_about_a_closed_course_so_nothing_in_it_looks_removed() {
    let (canvas, _) = start_canvas().await;
    // Finished courses may lose their fields without a word about it.
    canvas.change(|state| state.course(101).info = json!({ "id": 101 }));
    let source = canvas.connect(LoginKind::Token);
    for kind in KINDS {
        assert!(matches!(read(&source, kind).await, ReadResult::Blocked));
    }
    let asked = canvas.server.asked_addresses();
    let is_course_list = |address: &String| address.starts_with("/api/v1/courses?");
    assert!(asked.iter().all(is_course_list), "{asked:?}");
}

#[tokio::test]
async fn a_course_without_a_syllabus_makes_no_stored_one_look_removed() {
    let (canvas, _) = start_canvas().await;
    canvas.change(|state| state.course(101).info["syllabus_body"] = Value::Null);
    let source = canvas.connect(LoginKind::Token);
    let (records, is_complete) = unwrap(read(&source, RecordKind::Syllabus).await);
    assert!(records.is_empty() && !is_complete);
}

#[tokio::test]
async fn announcements_are_read_from_a_fixed_day_on() {
    let (canvas, _) = start_canvas().await;
    let source = canvas.connect(LoginKind::Token);
    // Also when the school moves the term, or old announcements would look removed.
    for term_starts_at in [
        None,
        Some("2026-08-24T06:00:00Z"),
        Some("2010-01-01T06:00:00Z"),
    ] {
        let course = CourseInput {
            external_id: "101".into(),
            term_starts_at: term_starts_at.map(|start| start.parse().unwrap()),
            ..CourseInput::default()
        };
        let first_seen_at = NOW.parse().unwrap();
        let kind = RecordKind::Announcement;
        unwrap(source.read(&course, first_seen_at, kind).await);
        let asked = canvas.server.asked_addresses();
        let dates = "&start_date=2016-10-08T12:00:00Z&end_date=2036-10-03T12:00:00Z&";
        assert!(asked.last().unwrap().contains(dates), "{asked:?}");
    }
}

#[tokio::test]
async fn a_file_opens_with_a_new_address_each_time() {
    let (canvas, _) = start_canvas().await;
    let source = canvas.connect(LoginKind::Token);
    let limits = FetchLimits {
        max_bytes: 5000,
        timeout: Duration::from_secs(20),
    };
    for _ in 0..2 {
        let (size, mut file) = source.open_file("101", "55", limits).await.unwrap();
        assert_eq!(size, Some(2048));
        let bytes = file.next_chunk().await.unwrap().unwrap();
        assert!(bytes.starts_with(b"Made-up content of file 55 "));
    }
    let mut asked = canvas.server.asked_addresses();
    assert_eq!(asked.len(), 4);
    asked.dedup();
    assert_ne!(asked[1], asked[3]);

    let locked = source.open_file("101", "57", limits).await.err().unwrap();
    assert_eq!(locked.code, ErrorCode::Blocked);
}

#[tokio::test]
async fn neither_a_score_nor_a_text_of_the_course_gets_into_the_log_or_an_error() {
    let (canvas, _) = start_canvas().await;
    let hidden = "hidden-words";
    canvas.change(|state| {
        let bio = state.course(101);
        bio.list("assignments")[0]["submission"]["score"] = json!(hidden);
        bio.list("files")[0]["size"] = json!(hidden);
        bio.list("pages")[0]["title"] = json!([hidden]);
    });
    let source = canvas.connect(LoginKind::Token);
    let log = ThreadLog::start();
    let (records, is_complete) = unwrap(read(&source, RecordKind::Assignment).await);
    assert!(records.len() == 2 && !is_complete);
    canvas.interfere("/101/files?", ALWAYS, FakeAnswer::status(403, "{}"));
    let (records, _) = unwrap(read(&source, RecordKind::File).await);
    // 55 can't be read, and the assignment that leads to 56 neither.
    assert_eq!(records.len(), 1);
    canvas.interfere("/101/pages", ALWAYS, FakeAnswer::status(403, "{}"));
    let ReadResult::Failed(error) = read(&source, RecordKind::Page).await else {
        panic!("a first page with a wrong field");
    };
    let told = format!(
        "{error} {error:?} {records:?} {} {}",
        error.describe_cause(),
        log.read()
    );
    assert!(told.contains("can't be read"), "{told}");
    // The file, which was asked for alone.
    assert!(told.contains("\"id\":\"55\""), "{told}");
    assert!(!told.contains(hidden), "{told}");
}
