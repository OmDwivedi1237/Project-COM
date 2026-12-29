//! The words for each state, and the reminders about the end of a token.
use engine::canvas::login::LoginKind;
use keyring_core::Entry;
use serde_json::{Value, json};
use support::describe_for_each_login;
use support::fake_canvas::state::TOKEN_OF_KIM;

use super::connect::{list_summaries, post, read_connection};
use super::fake_canvas::NOW;
use super::sync::{Synced, start_followed};

async fn show(synced: &Synced) -> Value {
    let connection = read_connection(&synced.app, "ana").await;
    json!([
        connection["state"],
        connection["words"],
        connection["is_problem"],
        connection["needs_token"]
    ])
}

fn set(synced: &Synced, what: &str) {
    let sql = format!("UPDATE connection SET {what}");
    synced.app.open_raw().execute_batch(&sql).unwrap();
}

#[tokio::test]
async fn each_state_has_its_words_and_says_how_old_the_data_is() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    // Whatever the time zone of the PC is, 5 days later the day stands there too.
    let show_at = |now: &str| synced.app.move_clock(now);
    for (now, words) in [
        ("2026-10-06T12:01:30Z", "Synced just now"),
        ("2026-10-06T12:13:00Z", "Synced 12 min ago"),
    ] {
        show_at(now);
        assert_eq!(show(&synced).await, json!(["working", words, false, false]));
    }
    for (problem, state, start, needs_token) in [
        ("login_refused", "expired", "Canvas login expired.", true),
        (
            "different_canvas_user",
            "expired",
            "The Canvas token on this PC belongs to another person.",
            true,
        ),
        (
            "blocked_by_school",
            "blocked",
            "Your school doesn't let apps read Canvas.",
            false,
        ),
        (
            "blocked",
            "blocked",
            "Your school doesn't let apps read Canvas.",
            false,
        ),
        (
            "offline",
            "offline",
            "Canvas can't be reached. The app tries again by itself.",
            false,
        ),
        (
            "canvas_busy",
            "offline",
            "Canvas can't be reached. The app tries again by itself.",
            false,
        ),
    ] {
        set(&synced, &format!("last_problem = '{problem}'"));
        let shown = show(&synced).await;
        assert_eq!(shown[0], state, "{problem}");
        let words = shown[1].as_str().unwrap();
        assert!(
            words.starts_with(&format!("{start} Showing data from ")),
            "{words}"
        );
        assert_eq!([&shown[2], &shown[3]], [&json!(true), &json!(needs_token)]);
    }
    // The tray has the same words.
    assert_eq!(hear(&synced, "ana").await, show(&synced).await[1]);
    assert_eq!(hear(&synced, "ben").await, "Canvas isn't connected");
}

#[tokio::test]
async fn the_time_is_that_of_the_oldest_data_and_never_of_a_try() {
    use support::fake_canvas::server::FakeAnswer;
    use support::fake_canvas::state::ALWAYS;
    let synced = start_followed(LoginKind::Token).await;
    let read = async |field: &str| read_connection(&synced.app, "ana").await[field].clone();
    // The courses are chosen, and nothing of them is there.
    assert_eq!(read("words").await, "Nothing was read yet");
    synced.tick("2026-10-06T12:01:00Z").await;
    synced.move_clock("2026-10-06T12:20:00Z");
    let broken = FakeAnswer::status(500, "{}");
    synced
        .canvas
        .interfere("/courses/101/pages", ALWAYS, broken);
    support::fast_time::run_fast(synced.press_sync_now()).await;
    // What was not read is named, and the rest is new.
    assert_eq!(read("age").await, "Synced just now");

    // Weeks later it still fails, and then Canvas is away. That one kind doesn't make the others look old.
    synced.move_clock("2026-10-20T12:00:00Z");
    support::fast_time::run_fast(synced.press_sync_now()).await;
    let named = " Not read: BIO 101: pages. Showing data from ";
    for problem in ["offline", "blocked_by_school", "login_refused"] {
        set(&synced, &format!("last_problem = '{problem}'"));
        let words = read("words").await;
        assert!(words.as_str().unwrap().contains(named), "{words}");
        assert_eq!(read("age").await, "Synced just now", "{problem}");
    }

    let broken = FakeAnswer::status(500, "{}");
    synced.canvas.interfere("/", ALWAYS, broken);
    let tick = synced.tick("2026-10-31T12:00:00Z");
    support::fast_time::run_fast(tick).await;
    let words = read("words").await;
    assert!(
        words.as_str().unwrap().contains("Showing data from "),
        "{words}"
    );
}

#[tokio::test]
async fn after_the_last_day_nothing_is_said_that_only_canvas_knows() {
    use support::fake_canvas::server::FakeAnswer;
    let synced = start_followed(LoginKind::Token).await;
    let down = FakeAnswer::status(500, "{}");
    synced.canvas.interfere("/", usize::MAX, down);
    let tick = synced.tick("2026-11-07T18:00:00Z");
    support::fast_time::run_fast(tick).await;
    assert_eq!(list_reminders(&synced), [""; 0]);
    let shown = show(&synced).await;
    assert_eq!(shown[0], "offline");
    assert!(!shown[1].as_str().unwrap().contains("token"), "{shown}");
}

/// The first words that the tray gets.
async fn hear(synced: &Synced, owner: &str) -> String {
    let (send, mut words) = tokio::sync::mpsc::unbounded_channel();
    let show = |text| send.send(text).unwrap();
    let tell = synced
        .app
        .engine
        .tell_canvas_state(synced.app.owner(owner), show);
    tokio::select! {
        () = tell => unreachable!("it never ends"),
        text = words.recv() => text.unwrap(),
    }
}

#[tokio::test]
async fn the_tray_hears_at_once_when_a_sync_begins_and_when_it_has_ended() {
    let synced = start_followed(LoginKind::Token).await;
    let heard = std::sync::Mutex::new(Vec::new());
    let ana = synced.app.owner("ana");
    let show = |words| heard.lock().unwrap().push(words);
    let press = async {
        synced.press_sync_now().await;
        // Long before the minute is over.
        while heard.lock().unwrap().last().unwrap() != "Synced just now" {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    };
    tokio::select! {
        () = synced.app.engine.tell_canvas_state(ana, show) => unreachable!("it never ends"),
        () = press => {}
    }
    assert!(
        heard
            .lock()
            .unwrap()
            .contains(&"The first sync is under way".to_owned())
    );
}

#[tokio::test]
async fn offline_never_hides_that_the_token_ends_soon_or_is_missing() {
    let synced = start_followed(LoginKind::Token).await;
    set(&synced, "last_problem = 'offline'");
    synced.app.move_clock("2026-11-04T18:00:00Z");
    let shown = show(&synced).await;
    assert_eq!(shown[0], "offline");
    let words = shown[1].as_str().unwrap();
    assert!(
        words.contains("Your Canvas token expires tomorrow."),
        "{words}"
    );

    let entry = Entry::new(synced.app.owner("ana").as_str(), "canvas_token").unwrap();
    entry.delete_credential().unwrap();
    let shown = show(&synced).await;
    assert_eq!(shown[0], "expired");
    let words = shown[1].as_str().unwrap();
    // Where a new one is entered is another place on the phone, so the page says it.
    assert_eq!(
        words,
        "The Canvas token is missing on this PC. Nothing was read yet."
    );
}

fn list_reminders(synced: &Synced) -> Vec<String> {
    let summaries = list_summaries(&synced.app).into_iter();
    summaries
        .filter(|it| it.starts_with("Your Canvas token"))
        .collect()
}

/// The token of `start_followed` ends on November 5, and the school is in Denver.
#[tokio::test]
async fn a_reminder_comes_7_3_and_1_days_before_the_end_by_the_calendar_of_the_school() {
    let synced = start_followed(LoginKind::Token).await;
    // Still October 28 in Denver.
    synced.tick("2026-10-29T05:30:00Z").await;
    assert_eq!(list_reminders(&synced), [""; 0]);
    assert_eq!(synced.state().await, "working");
    synced.tick("2026-10-29T06:40:00Z").await;
    synced.tick("2026-10-30T18:00:00Z").await;
    let seven = "Your Canvas token expires in 7 days";
    assert_eq!(list_reminders(&synced), [seven]);
    let shown = show(&synced).await;
    // A moment and not an age: a screen reader reads a problem out each time that its words change.
    let start = "Your Canvas token expires in 6 days. Synced ";
    let words = shown[1].as_str().unwrap();
    assert!(
        words.starts_with(start) && !words.contains("just now"),
        "{words}"
    );
    assert_eq!([&shown[2], &shown[3]], [&json!(true), &json!(true)]);
    // The PC was off for more than the 3 days before the end.
    synced.tick("2026-11-04T18:00:00Z").await;
    let one = "Your Canvas token expires tomorrow";
    assert_eq!(list_reminders(&synced), [seven, one]);
    // After the day it can still work.
    let synced = synced.restart();
    synced.tick("2026-11-07T18:00:00Z").await;
    assert_eq!(list_reminders(&synced), [seven, one]);
    let shown = show(&synced).await;
    assert_eq!(shown[0], "expiring");
    let words = shown[1].as_str().unwrap();
    assert!(words.contains("was to expire on Thu Nov 5."), "{words}");

    // Another token starts again from the beginning.
    synced.canvas.change(|state| {
        let sam = state.logins["made-up-token-of-sam"].clone();
        state.logins.insert("made-up-token-2-of-sam".into(), sam);
    });
    let new =
        json!({ "address": null, "token": "made-up-token-2-of-sam", "expires_on": "2026-11-14" });
    let answer = post(&synced.app, "ana", "/api/canvas/token", new).await;
    assert!(answer.status.is_success(), "{}", answer.json());
    synced.wait().await;
    synced.press_sync_now().await;
    assert_eq!(list_reminders(&synced), [seven, one, seven]);
}

#[tokio::test]
async fn the_reminder_comes_also_while_canvas_is_away_and_only_to_its_owner() {
    use support::fake_canvas::server::FakeAnswer;
    let synced = start_followed(LoginKind::Token).await;
    let kim = json!({ "address": synced.canvas.server.origin, "token": TOKEN_OF_KIM, "expires_on": "2026-12-05" });
    let answer = post(&synced.app, "ben", "/api/canvas/connect", kim).await;
    assert!(answer.status.is_success(), "{}", answer.json());
    synced
        .canvas
        .interfere("/", usize::MAX, FakeAnswer::status(500, "{}"));
    let tick = synced.tick("2026-11-02T18:00:00Z");
    support::fast_time::run_fast(tick).await;
    let owners = "SELECT DISTINCT owner_id FROM activity WHERE kind = 'canvas_token_expires'";
    assert_eq!(synced.list(owners), [synced.app.owner("ana").as_str()]);
    assert_eq!(synced.count("connection WHERE reminded_days = 3"), 1);
    assert_eq!(
        list_reminders(&synced),
        ["Your Canvas token expires in 3 days"]
    );
}

describe_for_each_login! {
    async fn only_a_token_ever_expires(login: LoginKind) {
        let synced = start_followed(login).await;
        synced.tick(NOW).await;
        synced.tick("2026-11-04T18:00:00Z").await;
        let is_token = login == LoginKind::Token;
        assert_eq!(synced.state().await, if is_token { "expiring" } else { "working" });
        assert_eq!(list_reminders(&synced).len(), usize::from(is_token));
        let connection = read_connection(&synced.app, "ana").await;
        assert_eq!(connection["expires_on"].is_null(), !is_token);
    }
}
