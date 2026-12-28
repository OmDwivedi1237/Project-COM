//! What is special about the official login. Everything else runs for both, with `describe_for_each_login!`.
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use engine::canvas::canvas_source::{CanvasSource, CourseState, ReadResult};
use engine::canvas::login::{CanvasLogin, LoginKind};
use engine::canvas::map_records::CourseInput;
use engine::core::errors::{AppError, ErrorCode, Result};
use engine::core::public_fetch::Network;
use engine::core::secret::Secret;
use jiff::{SignedDuration, Timestamp};
use rules::sources::records::RecordKind;
use support::describe_for_each_login;
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::ALWAYS;

use super::fake_canvas::{NOW, read, start_canvas, unwrap};
use super::read_records::KINDS;

describe_for_each_login! {
    async fn a_sync_of_three_hours_reads_everything(login: LoginKind) {
        let (canvas, clock) = start_canvas().await;
        canvas.change(|state| state.question_takes = SignedDuration::from_mins(5));
        let source = canvas.connect(login);
        let start: Timestamp = NOW.parse().unwrap();
        while clock.now() < start + SignedDuration::from_hours(3) {
            for kind in KINDS {
                let (records, is_complete) = unwrap(read(&source, kind).await);
                assert!(is_complete && !records.is_empty(), "{kind:?}");
            }
        }
        let renewed = canvas.change(|state| state.renewed);
        match login {
            LoginKind::Token => assert_eq!(renewed, 0),
            // The first access, and two renewals at least.
            LoginKind::OfficialLogin => assert!(renewed >= 3, "{renewed}"),
        }
        // It renews in time: a refused question would be there twice in a row.
        let asked = canvas.server.asked_addresses();
        assert!(asked.windows(2).all(|two| two[0] != two[1]));
    }
}

#[tokio::test]
async fn an_access_that_canvas_ends_early_is_renewed_once_and_the_question_asked_again() {
    let (canvas, _) = start_canvas().await;
    let source = canvas.connect(LoginKind::OfficialLogin);
    source.who_am_i().await.unwrap();
    let ended = canvas.change(|state| state.logins.remove("made-up-access-1-of-sam"));
    assert!(ended.is_some());
    source.who_am_i().await.unwrap();
    let asked = canvas.server.asked().into_iter();
    let sent: Vec<_> = asked.map(|asked| asked.authorization.unwrap()).collect();
    assert_eq!(
        sent,
        [
            "Bearer made-up-access-1-of-sam",
            "Bearer made-up-access-1-of-sam",
            "Bearer made-up-access-2-of-sam"
        ]
    );

    // A closed page looks the same at first.
    canvas.interfere("/assignments", ALWAYS, FakeAnswer::status(401, "{}"));
    let closed = read(&source, RecordKind::Assignment).await;
    assert!(matches!(closed, ReadResult::Blocked), "{closed:?}");
    assert_eq!(canvas.change(|state| state.renewed), 3);
}

#[tokio::test]
async fn a_school_that_takes_back_its_yes_ends_the_login() {
    let (canvas, clock) = start_canvas().await;
    let source = canvas.connect(LoginKind::OfficialLogin);
    source.who_am_i().await.unwrap();
    canvas.change(|state| state.is_approved = false);
    for now in [NOW, "2026-10-06T14:00:00Z"] {
        clock.move_to(now.parse().unwrap());
        let error = source.list_courses(CourseState::Active).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::LoginRefused, "{now}");
    }
}

#[tokio::test]
async fn a_renewal_that_is_cut_off_by_the_time_limit_of_a_list_does_not_end_the_login() {
    let (canvas, clock) = start_canvas().await;
    let source = canvas.connect(LoginKind::OfficialLogin);
    source.who_am_i().await.unwrap();
    clock.move_to("2026-10-06T12:58:00Z".parse().unwrap());
    canvas.change(|state| state.renewal_takes = Duration::from_secs(3600));
    // Nothing goes over the network before the renewal, so the clock of tokio may jump.
    tokio::time::pause();
    let error = source.list_courses(CourseState::Active).await.unwrap_err();
    tokio::time::resume();
    assert_eq!(error.code, ErrorCode::Offline);
    assert_eq!(canvas.change(|state| state.renewed), 1);

    canvas.change(|state| state.renewal_takes = Duration::ZERO);
    assert!(source.list_courses(CourseState::Active).await.is_ok());
    assert_eq!(canvas.change(|state| state.renewed), 2);
}

/// Every question takes long, but none too long, and all pages are closed. Nothing goes over the network.
struct SlowLogin;

#[async_trait]
impl CanvasLogin for SlowLogin {
    fn kind(&self) -> LoginKind {
        LoginKind::OfficialLogin
    }

    async fn get_access(&self) -> Result<Secret> {
        tokio::time::sleep(Duration::from_secs(14 * 60)).await;
        Err(AppError::new(ErrorCode::Blocked, "Closed."))
    }

    async fn renew_after_refusal(&self) -> Result<bool> {
        Ok(false)
    }
}

#[tokio::test(start_paused = true)]
async fn one_kind_of_a_course_takes_a_quarter_of_an_hour_at_most() {
    let login = Arc::new(SlowLogin);
    let source = CanvasSource::new("https://school.example", login, Network::closed()).unwrap();
    let course = CourseInput {
        external_id: "101".into(),
        ..CourseInput::default()
    };
    let start = tokio::time::Instant::now();
    let first_seen_at = NOW.parse().unwrap();
    let result = source.read(&course, first_seen_at, RecordKind::File).await;
    let ReadResult::Failed(error) = result else {
        panic!("it went on for {:?}", start.elapsed());
    };
    assert_eq!(error.code, ErrorCode::Offline);
    assert_eq!(start.elapsed().as_secs(), 15 * 60);
}
