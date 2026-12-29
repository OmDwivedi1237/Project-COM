//! A sync that is stopped, joined, or overtaken in the middle.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use engine::canvas::login::{CanvasLogin, LoginKind};
use engine::core::errors::Result;
use engine::core::secret::Secret;
use keyring_core::{Entry, Error, mock};
use serde_json::json;
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::{ALWAYS, TOKEN_OF_KIM, TOKEN_OF_SAM};
use support::fast_time::run_fast;
use tokio::sync::Semaphore;

use super::connect::{EXPIRES_ON, list_summaries, post, read_connection};
use super::sync::{Synced, start_followed};

/// Lets a number of questions through. The next one waits for the test.
struct Gate {
    left: AtomicUsize,
    is_reached: Semaphore,
    is_open: Semaphore,
}

struct GatedLogin(Arc<Gate>);

#[async_trait]
impl CanvasLogin for GatedLogin {
    fn kind(&self) -> LoginKind {
        LoginKind::Token
    }

    async fn get_access(&self) -> Result<Secret> {
        if self.0.left.fetch_sub(1, Ordering::SeqCst) == 0 {
            self.0.is_reached.add_permits(1);
            let _open = self.0.is_open.acquire().await.unwrap();
        }
        Ok(Secret::new(TOKEN_OF_SAM))
    }

    async fn renew_after_refusal(&self) -> Result<bool> {
        Ok(false)
    }
}

fn add_gate(synced: &Synced, questions: usize) -> Arc<Gate> {
    let gate = Arc::new(Gate {
        left: AtomicUsize::new(questions),
        is_reached: Semaphore::new(0),
        is_open: Semaphore::new(0),
    });
    let source = synced.canvas.connect_with(GatedLogin(Arc::clone(&gate)));
    let ana = synced.app.owner("ana");
    synced.app.engine.use_canvas_source(ana, Arc::new(source));
    gate
}

/// Who the student is, the courses, and the first list have been answered. The second list of BIO waits.
async fn stop_in_the_middle(synced: &Synced) -> Arc<Gate> {
    let gate = add_gate(synced, 3);
    synced.move_clock("2026-10-06T12:01:00Z");
    let tasks = synced.app.engine.check_jobs().await.unwrap();
    // They go on by themselves.
    drop(tasks);
    let reached = gate.is_reached.acquire();
    tokio::time::timeout(Duration::from_secs(20), reached)
        .await
        .expect("the sync asks for more")
        .unwrap()
        .forget();
    gate
}

const RUNS: &str = "SELECT outcome || coalesce(': ' || problem, '') FROM sync_run ORDER BY rowid";

#[tokio::test]
async fn sync_now_during_a_run_joins_it_and_makes_it_read_everything() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    // Only BIO is due again, because of its deadline.
    let gate = add_gate(&synced, 3);
    synced.move_clock("2026-10-06T12:32:00Z");
    drop(synced.app.engine.check_jobs().await.unwrap());
    gate.is_reached.acquire().await.unwrap().forget();
    let asked = synced.canvas.server.asked().len();
    let runs = synced.count("sync_run");
    for _ in 0..3 {
        let answer = synced.app.request("ana", "POST", "/api/canvas/sync", None);
        assert!(answer.await.status.is_success());
    }
    assert_eq!(
        read_connection(&synced.app, "ana").await["is_syncing"],
        true
    );
    assert_eq!(synced.canvas.server.asked().len(), asked);
    gate.is_open.add_permits(1);
    synced.wait().await;
    let asked = synced.canvas.server.asked_addresses().split_off(asked);
    let count = |part: &str| asked.iter().filter(|it| it.contains(part)).count();
    assert_eq!(count("/courses/102/assignments"), 1, "{asked:?}");
    assert_eq!(count("/courses/101/modules?"), 1);
    assert_eq!(synced.count("sync_run"), runs);
    assert_eq!(synced.canvas.server.most_at_once(), 1);
}

#[tokio::test]
async fn a_replaced_token_ends_the_run_and_nothing_of_it_is_stored_any_more() {
    let synced = start_followed(LoginKind::Token).await;
    let gate = stop_in_the_middle(&synced).await;
    let kinds = "SELECT DISTINCT kind FROM source_record";
    assert_eq!(synced.list(kinds), ["assignment"]);
    // What the old question will bring is not what the new token reads.
    synced.canvas.change(|state| {
        state.course(101).list("modules").clear();
        state.logins.insert(
            "made-up-token-2-of-sam".into(),
            state.logins[TOKEN_OF_SAM].clone(),
        );
    });
    let old = json!([{ "id": 77, "name": "From the old login", "items": [] }]);
    synced
        .canvas
        .interfere("/courses/101/modules", 1, FakeAnswer::json(old));
    let new =
        json!({ "address": null, "token": "made-up-token-2-of-sam", "expires_on": EXPIRES_ON });
    let answer = post(&synced.app, "ana", "/api/canvas/token", new).await;
    assert!(answer.status.is_success());
    gate.is_open.add_permits(1);
    synced.wait().await;
    assert_eq!(
        synced.count("source_record WHERE title = 'From the old login'"),
        0
    );
    let runs = synced.list(RUNS);
    assert_eq!(runs[1..], ["failed: The login was replaced.", "ok"]);
    assert_eq!(synced.count("source_record WHERE kind = 'page'"), 2);
    let asked = synced.canvas.server.asked().into_iter().rev();
    let last = asked.map(|asked| asked.authorization.unwrap()).next();
    assert_eq!(last.unwrap(), "Bearer made-up-token-2-of-sam");
}

#[tokio::test]
async fn a_course_that_is_no_longer_followed_gets_nothing_more() {
    let synced = start_followed(LoginKind::Token).await;
    let gate = stop_in_the_middle(&synced).await;
    let items = synced.count("source_record");
    synced.follow("ana", &["ART 102"]).await;
    gate.is_open.add_permits(1);
    synced.wait().await;
    assert_eq!(synced.count("source_record"), items);
    let courses =
        "SELECT DISTINCT external_id FROM sync_part JOIN course ON id = course_id ORDER BY 1";
    assert_eq!(synced.list(courses), ["101", "102"]);
    let asked = synced.canvas.server.asked_addresses();
    assert!(!asked.iter().any(|it| it.contains("/courses/101/pages")));
    assert_eq!(synced.list(RUNS)[1], "ok");
}

#[tokio::test]
async fn a_run_that_the_app_did_not_survive_is_closed_and_what_it_found_is_told() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    // As if the PC had gone off before the end.
    let sql = "UPDATE sync_run SET outcome = 'running', finished_at = NULL WHERE rowid = 2;
        DELETE FROM activity WHERE kind = 'canvas_synced';
        DELETE FROM sync_part WHERE kind NOT IN ('assignment', 'module')";
    synced.app.open_raw().execute_batch(sql).unwrap();
    let items = synced.count("source_record");
    let asked = synced.canvas.server.asked().len();
    let mut seen = list_summaries(&synced.app).len();
    let synced = synced.restart();
    synced.tick("2026-10-06T12:03:00Z").await;
    assert_eq!(
        synced.list(RUNS)[1..],
        ["failed: The app ended in the middle.", "ok"]
    );
    assert_eq!(
        synced.take_news(&mut seen),
        [format!("BIO 101: {items} items added")]
    );
    // It goes on where the other one was.
    let asked = synced.canvas.server.asked_addresses().split_off(asked);
    assert!(
        !asked.iter().any(|it| it.contains("/assignments")),
        "{asked:?}"
    );
    assert!(asked.iter().any(|it| it.contains("/courses/101/pages")));
}

#[tokio::test]
async fn offline_changes_nothing_and_is_tried_again_soon_but_not_each_minute() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let items = synced.count("source_record WHERE removed_at IS NULL");
    synced
        .canvas
        .interfere("/", ALWAYS, FakeAnswer::status(500, "{}"));
    let mut runs = synced.count("sync_run");
    let mut tried = Vec::new();
    for minute in 1..=30 {
        run_fast(synced.tick(&format!("2026-10-06T13:{minute:02}:00Z"))).await;
        let now = synced.count("sync_run");
        if now > runs {
            tried.push(minute);
        }
        runs = now;
    }
    assert_eq!(tried, [1, 3, 5, 9, 17, 27]);
    assert_eq!(synced.state().await, "offline");
    assert_eq!(
        synced.count("source_record WHERE removed_at IS NULL"),
        items
    );
    // The state says it. A second line about the job would say the same.
    let health = synced.app.get("/api/health").await.json();
    assert!(!health.to_string().contains("sync"), "{health}");
    synced.canvas.end_troubles();
    synced.press_sync_now().await;
    assert_eq!(synced.state().await, "working");
}

#[tokio::test]
async fn a_canvas_that_goes_away_in_the_middle_keeps_what_was_read_and_the_next_run_goes_on() {
    let synced = start_followed(LoginKind::Token).await;
    let gate = stop_in_the_middle(&synced).await;
    synced
        .canvas
        .interfere("/", ALWAYS, FakeAnswer::status(500, "{}"));
    gate.is_open.add_permits(1);
    run_fast(synced.wait()).await;
    assert!(synced.list(RUNS)[1].starts_with("failed: "));
    assert_eq!(
        synced.list("SELECT DISTINCT kind FROM source_record"),
        ["assignment"]
    );
    assert_eq!(synced.state().await, "offline");
    synced.canvas.end_troubles();
    let asked = synced.canvas.server.asked().len();
    synced.tick("2026-10-06T12:03:00Z").await;
    let asked = synced.canvas.server.asked_addresses().split_off(asked);
    assert!(
        !asked
            .iter()
            .any(|it| it.contains("/courses/101/assignments"))
    );
    assert!(synced.count("source_record WHERE kind = 'module'") > 0);
}

#[tokio::test]
async fn a_refused_login_is_kept_through_an_offline_time_and_tried_hourly() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let items = synced.count("source_record WHERE removed_at IS NULL");
    synced
        .canvas
        .change(|state| state.logins.remove(TOKEN_OF_SAM));
    synced.tick("2026-10-06T13:01:00Z").await;
    assert_eq!(synced.state().await, "expired");
    let asked = synced.canvas.server.asked().len();
    synced.stay_on("2026-10-06T14:00:00Z").await;
    assert_eq!(synced.canvas.server.asked().len(), asked);
    synced.stay_on("2026-10-06T14:01:00Z").await;
    assert_eq!(synced.canvas.server.asked().len(), asked + 1);
    synced
        .canvas
        .interfere("/", ALWAYS, FakeAnswer::status(500, "{}"));
    run_fast(synced.tick("2026-10-06T15:01:00Z")).await;
    assert_eq!(synced.state().await, "expired");
    assert_eq!(
        synced.count("source_record WHERE removed_at IS NULL"),
        items
    );
}

#[tokio::test]
async fn a_token_of_another_person_brings_nothing_into_the_data_of_this_one() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let changes = synced.count("record_change");
    // As after the restore of a backup: the store of Windows has the token of Kim.
    let kim = synced
        .canvas
        .change(|state| state.logins[TOKEN_OF_KIM].clone());
    synced.canvas.change(|state| {
        state.logins.insert(TOKEN_OF_SAM.into(), kim);
        state.course(101).shift_dates(7);
    });
    synced.tick("2026-10-06T13:01:00Z").await;
    assert_eq!(synced.count("record_change"), changes);
    let connection = read_connection(&synced.app, "ana").await;
    assert_eq!(connection["state"], "expired");
    let words = connection["words"].as_str().unwrap();
    assert!(words.contains("belongs to another person"), "{words}");
    // The list of courses under "Courses" isn't read with it either.
    let read = post(
        &synced.app,
        "ana",
        "/api/courses/read",
        json!({ "older": false }),
    )
    .await;
    assert_eq!(read.json()["error"]["code"], "different_canvas_user");
}

#[tokio::test]
async fn a_store_that_windows_does_not_open_is_told_with_the_name_of_the_job() {
    let synced = start_followed(LoginKind::Token).await;
    // For the official login only the sync itself opens the store, and the mock fails once.
    let sql = "UPDATE connection SET kind = 'official_login'";
    synced.app.open_raw().execute_batch(sql).unwrap();
    let synced = synced.restart();
    let entry = Entry::new(synced.app.owner("ana").as_str(), "canvas_token").unwrap();
    let credential: &mock::Cred = entry.as_any().downcast_ref().unwrap();
    credential.set_error(Error::NoStorageAccess("made up".into()));
    synced.tick("2026-10-06T12:20:00Z").await;
    let health = synced.app.get("/api/health").await.json();
    let words = health["job_problems"][0]["message"].as_str().unwrap();
    let start = "The Canvas sync didn't work. Windows didn't open its store for passwords";
    assert!(words.starts_with(start), "{words}");
    synced.tick("2026-10-06T12:40:00Z").await;
    let health = synced.app.get("/api/health").await.json();
    assert_eq!(health["job_problems"], json!([]));
}

#[tokio::test]
async fn after_a_clock_that_was_ahead_the_app_goes_on_as_always() {
    for is_down in [false, true] {
        let synced = start_followed(LoginKind::Token).await;
        synced.tick("2026-10-06T12:01:00Z").await;
        if is_down {
            let down = FakeAnswer::status(500, "{}");
            synced.canvas.interfere("/", ALWAYS, down);
        }
        run_fast(synced.tick("2026-10-08T12:00:00Z")).await;
        synced.canvas.end_troubles();
        let runs = synced.count("sync_run");
        synced.move_clock("2026-10-06T12:04:00Z");
        synced.stay_on("2026-10-06T12:25:00Z").await;
        assert_eq!(synced.count("sync_run"), runs + 1, "{is_down}");
        let connection = read_connection(&synced.app, "ana").await;
        assert_eq!(connection["words"], "Synced 24 min ago", "{is_down}");
    }
}

#[tokio::test]
async fn after_waking_up_offline_the_next_try_reads_what_waking_up_would_have_read() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let down = FakeAnswer::status(500, "{}");
    synced.canvas.interfere("/", ALWAYS, down);
    run_fast(synced.tick("2026-10-06T12:20:00Z")).await;
    assert_eq!(synced.state().await, "offline");
    synced.canvas.end_troubles();
    synced.stay_on("2026-10-06T12:22:00Z").await;
    // Neither course was due by its own pause.
    let parts = "sync_part WHERE finished_at = '2026-10-06T12:22:00Z'";
    assert_eq!(synced.count(parts), 14);
    let connection = read_connection(&synced.app, "ana").await;
    assert_eq!(connection["words"], "Synced just now");
}

#[tokio::test]
async fn if_reading_the_courses_finds_canvas_away_the_sync_tries_again_soon() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    synced.move_clock("2026-10-06T12:05:00Z");
    let down = FakeAnswer::status(500, "{}");
    synced.canvas.interfere("/", ALWAYS, down);
    let older = json!({ "older": false });
    run_fast(post(&synced.app, "ana", "/api/courses/read", older)).await;
    assert_eq!(synced.state().await, "offline");
    synced.canvas.end_troubles();
    synced.stay_on("2026-10-06T12:07:00Z").await;
    assert_eq!(synced.state().await, "working");
}

#[tokio::test]
async fn a_page_that_is_always_too_much_for_canvas_does_not_hold_up_the_others() {
    let synced = start_followed(LoginKind::Token).await;
    let busy = FakeAnswer::status(429, "{}");
    synced
        .canvas
        .interfere("/courses/101/assignments", ALWAYS, busy);
    run_fast(synced.tick("2026-10-06T12:01:00Z")).await;
    run_fast(synced.stay_on("2026-10-06T12:03:00Z")).await;
    assert!(synced.count("source_record WHERE kind = 'page'") > 0);
    let connection = read_connection(&synced.app, "ana").await;
    let words = connection["words"].as_str().unwrap();
    assert!(words.contains("Not read: BIO 101: assignments."), "{words}");
}

#[tokio::test]
async fn a_list_of_courses_that_the_old_login_brings_is_not_stored_under_the_new_one() {
    let synced = start_followed(LoginKind::Token).await;
    let gate = add_gate(&synced, 0);
    let older = json!({ "older": false });
    let read = post(&synced.app, "ana", "/api/courses/read", older);
    let replace = async {
        gate.is_reached.acquire().await.unwrap().forget();
        synced.canvas.change(|state| {
            let sam = state.logins[TOKEN_OF_SAM].clone();
            state.logins.insert("made-up-token-2-of-sam".into(), sam);
        });
        let new =
            json!({ "address": null, "token": "made-up-token-2-of-sam", "expires_on": EXPIRES_ON });
        let answer = post(&synced.app, "ana", "/api/canvas/token", new).await;
        assert!(answer.status.is_success());
        synced.wait().await;
        let old = json!([{ "id": 900, "name": "From the old login", "course_code": "OLD" }]);
        synced
            .canvas
            .interfere("/courses?", 1, FakeAnswer::json(old));
        gate.is_open.add_permits(1);
    };
    let (answer, ()) = tokio::join!(read, replace);
    assert_eq!(synced.count("course WHERE external_id = '900'"), 0);
    assert_eq!(answer.json()["error"]["code"], "conflict");
}

#[tokio::test]
async fn a_full_disk_is_told_as_that_and_not_as_a_gap_in_canvas() {
    let synced = start_followed(LoginKind::Token).await;
    // SQLite says that the disk is full, too, when a table has no number left for another row.
    let sql = "CREATE TABLE made_up (number INTEGER PRIMARY KEY AUTOINCREMENT);
        INSERT INTO made_up VALUES (9223372036854775807);
        CREATE TRIGGER no_space AFTER INSERT ON source_record
        BEGIN INSERT INTO made_up VALUES (NULL); END;";
    synced.app.open_raw().execute_batch(sql).unwrap();
    synced.tick("2026-10-06T12:01:00Z").await;
    let health = synced.app.get("/api/health").await.json();
    assert_eq!(
        health["job_problems"][0]["message"],
        "The Canvas sync didn't work. The disk is full. Free some space."
    );
    let connection = read_connection(&synced.app, "ana").await;
    let words = connection["words"].as_str().unwrap();
    assert!(!words.contains("Canvas didn't give everything"), "{words}");
}
