//! The fake has to do what the tests of the sync count on.
use engine::canvas::canvas_source::{CanvasSource, CourseState, ReadResult};
use engine::canvas::login::LoginKind;
use engine::canvas::token_login::TokenLogin;
use engine::core::errors::ErrorCode;
use engine::core::secret::Secret;
use rules::sources::records::{RecordInput, RecordKind};
use serde_json::json;
use support::fake_canvas::sample_courses::make_course;
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::{FakeCanvas, FakeLogin, TOKEN_OF_KIM, TOKEN_OF_SAM};
use support::fakes::TestClock;
use support::fast_time::run_fast;

pub const NOW: &str = "2026-10-06T12:00:00Z";

pub async fn start_canvas() -> (FakeCanvas, TestClock) {
    let clock = TestClock::new(NOW.parse().unwrap());
    (FakeCanvas::start(&clock).await, clock)
}

/// Of the course 101.
pub async fn read(source: &CanvasSource, kind: RecordKind) -> ReadResult {
    let courses = source.list_courses(CourseState::Active).await.unwrap();
    let first_seen_at = NOW.parse().unwrap();
    source.read(&courses.items[0], first_seen_at, kind).await
}

pub fn unwrap(result: ReadResult) -> (Vec<RecordInput>, bool) {
    let ReadResult::Ok(found) = result else {
        panic!("{result:?}");
    };
    // What was found another way is never the whole.
    assert!(!(found.is_list_closed && found.is_complete));
    (found.records, found.is_complete)
}

#[tokio::test]
async fn it_gives_pages_slows_down_and_counts_the_questions_of_the_same_moment() {
    let (canvas, _) = start_canvas().await;
    let source = canvas.connect(LoginKind::Token);
    canvas.interfere("/courses", 2, FakeAnswer::status(429, ""));
    let courses = source.list_courses(CourseState::Active);
    let (courses, passed) = run_fast(courses).await;
    assert_eq!(courses.unwrap().items.len(), 3);
    assert!(passed.as_secs() >= 2 + 4);
    // Two refusals, and two pages of two.
    assert_eq!(canvas.server.asked().len(), 4);
    assert_eq!(canvas.server.most_at_once(), 1);
}

#[tokio::test]
async fn its_courses_and_items_come_move_and_go() {
    let (canvas, _) = start_canvas().await;
    let source = canvas.connect(LoginKind::Token);
    canvas.change(|state| {
        state.course(101).shift_dates(7);
        state.course(101).list("assignments").remove(1);
        state.courses.retain(|course| course.info["id"] != 102);
        state.page_size = 100;
        let old = (1000..1200).map(|id| make_course(id, "OLD", "completed"));
        state.courses.extend(old);
    });
    let old = source.list_courses(CourseState::Completed).await.unwrap();
    assert_eq!(old.items.len(), 201);
    let (records, _) = unwrap(read(&source, RecordKind::Assignment).await);
    assert_eq!(records.len(), 2);
    let moved = "2026-10-16T03:59:00Z".parse().unwrap();
    assert_eq!(records[0].due_at, Some(moved));
    let active = source.list_courses(CourseState::Active).await.unwrap();
    assert_eq!(active.items.len(), 2);
}

#[tokio::test]
async fn it_knows_who_asks_and_lets_nobody_in_whose_time_is_over() {
    let (canvas, clock) = start_canvas().await;
    let connect = |token: &str| canvas.connect_with(TokenLogin::new(Secret::new(token)));
    canvas.change(|state| {
        let ends_at = Some("2026-10-06T13:00:00Z".parse().unwrap());
        let person = json!({ "id": 7 });
        let login = FakeLogin {
            person,
            ends_at,
            courses: None,
        };
        state.logins.insert("made-up-short-token".into(), login);
    });
    let short = connect("made-up-short-token");
    assert_eq!(short.who_am_i().await.unwrap().name, None);
    for (token, id, name) in [
        (TOKEN_OF_SAM, "7", "Sam Example"),
        (TOKEN_OF_KIM, "8", "Kim Example"),
    ] {
        let person = connect(token).who_am_i().await.unwrap();
        assert_eq!(person.external_id, id);
        assert_eq!(person.name.as_deref(), Some(name));
        assert_eq!(person.time_zone.as_deref(), Some("America/Denver"));
    }
    clock.move_to("2026-10-06T13:00:00Z".parse().unwrap());
    for refused in [short, connect("made-up-nobody")] {
        let error = refused.who_am_i().await.err().unwrap();
        assert_eq!(error.code, ErrorCode::LoginRefused);
    }
}
