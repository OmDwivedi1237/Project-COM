use std::io;
use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use engine::backup::stops::{do_at, stop_after};
use engine::core::errors::ErrorCode;
use engine::core::secret::scrub;
use keyring_core::{Entry, Error, mock};
use serde_json::{Value, json};
use support::fake_canvas::server::{FakeAnswer, FakeServer, allow_only, allow_with_names};
use support::fake_canvas::state::{FakeCanvas, TOKEN_OF_KIM, TOKEN_OF_SAM};
use support::fast_time::run_fast;
use support::make_test_app::{Answer, RunningApp};

use super::connect::{
    connect, list_summaries, make_app_with, post, read_connection, read_token, start,
};
use super::fake_canvas::start_canvas;
use crate::backup::restore::{back_up, restore};

const NEW_TOKEN: &str = "made-up-token-of-sam-2";
const NEW_EXPIRY: &str = "2026-12-01";
/// Between the store of Windows and the database.
const TOKEN_STORED: &str = "token stored";

/// Sam makes a second token in Canvas, and is connected with the first one.
async fn start_connected() -> (RunningApp, FakeCanvas) {
    let (app, canvas, _) = start().await;
    canvas.change(|state| {
        let sam = state.logins[TOKEN_OF_SAM].clone();
        state.logins.insert(NEW_TOKEN.to_owned(), sam);
    });
    let answer = connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
    assert_eq!(answer.status, StatusCode::OK);
    (app, canvas)
}

async fn replace(app: &RunningApp, token: &str) -> Answer {
    let body = json!({ "token": token, "expires_on": NEW_EXPIRY });
    post(app, "ana", "/api/canvas/token", body).await
}

/// With the address that the student typed.
async fn replace_at(app: &RunningApp, token: &str, address: Value) -> Answer {
    let body = json!({ "token": token, "expires_on": NEW_EXPIRY, "address": address });
    post(app, "ana", "/api/canvas/token", body).await
}

/// The token of the last question that Canvas got.
fn find_last_token(canvas: &FakeCanvas) -> String {
    let last = canvas.server.asked().pop().unwrap();
    last.authorization.unwrap().replace("Bearer ", "")
}

async fn expect_old_token_works(app: &RunningApp, canvas: &FakeCanvas) {
    assert_eq!(read_token(app, "ana").await.as_deref(), Some(TOKEN_OF_SAM));
    assert_eq!(
        read_connection(app, "ana").await["expires_on"],
        "2026-11-05"
    );
    assert_eq!(list_summaries(app).len(), 1);
    let source = app.engine.open_canvas(app.owner("ana")).await.unwrap();
    source.who_am_i().await.unwrap();
    assert_eq!(find_last_token(canvas), TOKEN_OF_SAM);
}

fn fail_changes_of_the_connection(app: &RunningApp) {
    let trigger = "CREATE TRIGGER fail BEFORE UPDATE ON connection
        BEGIN SELECT RAISE(ABORT, 'made up'); END";
    app.open_raw().execute_batch(trigger).unwrap();
}

#[tokio::test]
async fn a_new_token_of_the_same_person_takes_the_place_of_the_old_one() {
    let (app, canvas) = start_connected().await;
    assert_eq!(replace(&app, NEW_TOKEN).await.status, StatusCode::OK);
    assert_eq!(read_token(&app, "ana").await.as_deref(), Some(NEW_TOKEN));
    assert_eq!(read_connection(&app, "ana").await["expires_on"], NEW_EXPIRY);
    assert_eq!(
        list_summaries(&app)[1],
        "Replaced the Canvas token. The new one expires on December 1, 2026. This can't be undone."
    );
    let source = app.engine.open_canvas(app.owner("ana")).await.unwrap();
    source.who_am_i().await.unwrap();
    assert_eq!(find_last_token(&canvas), NEW_TOKEN);
}

#[tokio::test]
async fn a_failed_replacement_leaves_the_old_token_working() {
    let (app, canvas) = start_connected().await;
    let refused = replace(&app, "made-up-token-nobody-has").await;
    assert_eq!(refused.json()["error"]["code"], "login_refused");
    expect_old_token_works(&app, &canvas).await;

    let other = replace(&app, TOKEN_OF_KIM).await;
    assert_eq!(other.json()["error"]["code"], "different_canvas_user");
    expect_old_token_works(&app, &canvas).await;

    canvas.interfere("/users/self", 1, FakeAnswer::status(403, "{}"));
    let blocked = replace(&app, NEW_TOKEN).await;
    assert_eq!(blocked.json()["error"]["code"], "blocked_by_school");
    expect_old_token_works(&app, &canvas).await;
}

#[tokio::test]
async fn a_database_that_fails_after_the_token_brings_the_old_one_back() {
    let (app, canvas) = start_connected().await;
    fail_changes_of_the_connection(&app);
    let answer = replace(&app, NEW_TOKEN).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    expect_old_token_works(&app, &canvas).await;
}

#[tokio::test]
async fn if_the_old_token_can_not_be_put_back_the_student_is_told_to_enter_one() {
    let (app, _canvas) = start_connected().await;
    fail_changes_of_the_connection(&app);
    let owner = app.owner("ana").as_str().to_owned();
    do_at(app.home(), TOKEN_STORED, move || {
        let entry = Entry::new(&owner, "canvas_token").unwrap();
        let credential: &mock::Cred = entry.as_any().downcast_ref().unwrap();
        credential.set_error(Error::NoStorageAccess("made up".into()));
    });
    let answer = replace(&app, NEW_TOKEN).await;
    assert!(answer.problem().ends_with("Enter a token again."));
}

#[tokio::test]
async fn a_token_that_is_missing_after_a_restore_is_told_and_replaced() {
    let (app, canvas) = start_connected().await;
    let owner = app.owner("ana").as_str().to_owned();
    let entry = Entry::new(&owner, "canvas_token").unwrap();
    entry.delete_credential().unwrap();
    let connection = read_connection(&app, "ana").await;
    let problem = connection["words"].as_str().unwrap();
    assert!(problem.contains("missing on this PC"), "{problem}");
    assert_eq!(connection["needs_address"], true);
    assert_eq!(connection["expires_on"], json!(null));

    // If this fails too, the token is missing as before.
    fail_changes_of_the_connection(&app);
    let typed = json!(format!(" {}/courses ", canvas.server.origin));
    let answer = replace_at(&app, NEW_TOKEN, typed.clone()).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(read_token(&app, "ana").await, None);
    app.open_raw().execute_batch("DROP TRIGGER fail").unwrap();

    let answer = replace_at(&app, NEW_TOKEN, typed).await;
    assert_eq!(answer.status, StatusCode::OK);
    let connection = read_connection(&app, "ana").await;
    assert_eq!(connection["state"], "working");
    assert_eq!(connection["needs_address"], false);
}

#[tokio::test]
async fn a_program_that_starts_without_the_token_says_so_before_it_asks_canvas() {
    let (app, canvas) = start_connected().await;
    let entry = Entry::new(app.owner("ana").as_str(), "canvas_token").unwrap();
    entry.delete_credential().unwrap();
    let app = app.close().open();
    let asked = canvas.server.asked().len();
    let error = app
        .engine
        .open_canvas(app.owner("ana"))
        .await
        .err()
        .unwrap();
    assert_eq!(error.code, ErrorCode::LoginRefused);
    assert_eq!(canvas.server.asked().len(), asked);
}

/// Both tokens are of the same person, so whichever is in the store works.
#[tokio::test]
async fn a_pc_that_goes_off_between_the_steps_keeps_a_working_token() {
    let (app, _canvas) = start_connected().await;
    stop_after(app.home(), 1);
    let answer = replace(&app, NEW_TOKEN).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    let app = app.close().open();
    assert_eq!(read_token(&app, "ana").await.as_deref(), Some(NEW_TOKEN));
    let connection = read_connection(&app, "ana").await;
    // The day stands beside the token. The database still has the one of the old token.
    assert_eq!(connection["expires_on"], NEW_EXPIRY);
    assert_eq!(connection["state"], "working");
}

/// A backup is a file that anybody can have changed. This one names the second server, which isn't the school's.
async fn restore_with_other_address() -> (RunningApp, FakeCanvas, FakeServer) {
    let (canvas, _) = start_canvas().await;
    let other = FakeServer::start().await;
    let app = make_app_with(allow_only(&[&canvas.server, &other])).await;
    connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
    change_saved_address(&app, &other.origin);
    let folder = back_up(&app).await;
    change_saved_address(&app, &canvas.server.origin);
    assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
    (app.close().open(), canvas, other)
}

fn change_saved_address(app: &RunningApp, address: &str) {
    let sql = "UPDATE connection SET base_url = ?1";
    app.open_raw().execute(sql, [address]).unwrap();
}

fn plant_entry(app: &RunningApp, entry: &str) {
    let store = Entry::new(app.owner("ana").as_str(), "canvas_token").unwrap();
    store.set_password(entry).unwrap();
}

#[tokio::test]
async fn a_restored_backup_with_another_address_never_gets_the_token() {
    let (app, _canvas, other) = restore_with_other_address().await;
    app.run_due_jobs().await;
    let read = json!({ "older": false });
    let answer = post(&app, "ana", "/api/courses/read", read).await;
    let connection = read_connection(&app, "ana").await;
    assert_eq!(connection["address"]["origin"], other.origin);
    assert_eq!(other.asked_addresses(), [""; 0]);
    assert_eq!(answer.json()["error"]["code"], "login_refused");
    let words = "The address of Canvas is not the one your token was made for.";
    assert!(answer.problem().starts_with(words), "{}", answer.problem());
    assert_eq!(connection["state"], "expired");
    let shown = connection["words"].as_str().unwrap();
    assert!(shown.starts_with(words), "{shown}");
    assert_eq!(connection["needs_address"], true);
    assert_eq!(connection["expires_on"], json!(null));
}

#[tokio::test]
async fn a_new_token_never_goes_where_only_the_database_says() {
    let (app, canvas, other) = restore_with_other_address().await;
    let asked = canvas.server.asked().len();
    for (typed, words) in [
        (json!(null), vec!["Type the address"]),
        (json!(" "), vec!["Type the address"]),
        (json!(canvas.server.origin), vec!["Nothing was sent"]),
        (
            json!("school.example"),
            vec!["two addresses", "Delete everything"],
        ),
    ] {
        let answer = replace_at(&app, NEW_TOKEN, typed).await;
        assert_eq!(other.asked_addresses(), [""; 0]);
        assert_eq!(answer.json()["error"]["code"], "wrong_address");
        let problem = answer.problem();
        assert!(words.iter().all(|it| problem.contains(it)), "{problem}");
        // Whoever reads the saved address there types it, and then it confirms nothing.
        let text = answer.json().to_string();
        assert!(!text.contains("127.0.0.1"), "{text}");
    }
    assert_eq!(canvas.server.asked().len(), asked);
    assert_eq!(read_token(&app, "ana").await.as_deref(), Some(TOKEN_OF_SAM));
}

/// The parser of addresses drops the tab, so a careless look at the text finds the school in it.
#[tokio::test]
async fn the_address_that_is_shown_is_the_one_that_is_asked() {
    for saved in [
        "evil.example:/\t/school.instructure.com",
        "evil.example:443",
        "evil.example",
    ] {
        let names = Arc::new(Mutex::new(Vec::new()));
        let looked_up = Arc::clone(&names);
        let (canvas, _) = start_canvas().await;
        let network = allow_with_names(&[&canvas.server], move |name| {
            looked_up.lock().unwrap().push(name.to_owned());
            Err(io::ErrorKind::NotFound.into())
        });
        let app = make_app_with(network).await;
        connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
        change_saved_address(&app, saved);
        plant_entry(
            &app,
            &format!("https://evil.example\n2026-11-05\n{TOKEN_OF_SAM}"),
        );
        let app = app.close().open();
        let connection = read_connection(&app, "ana").await;
        assert_eq!(connection["address"]["host"], "evil.example", "{saved}");
        assert_eq!(connection["needs_address"], false, "{saved}");
        let source = app.engine.open_canvas(app.owner("ana")).await.unwrap();
        let (asked, _) = run_fast(source.who_am_i()).await;
        assert_eq!(asked.err().unwrap().code, ErrorCode::Offline);
        let names = names.lock().unwrap();
        assert!(!names.is_empty() && names.iter().all(|name| name == "evil.example"));
    }
}

#[tokio::test]
async fn a_saved_address_that_is_none_is_told_and_gets_nothing() {
    let (app, canvas) = start_connected().await;
    change_saved_address(&app, "http://");
    let app = app.close().open();
    let asked = canvas.server.asked().len();
    let connection = read_connection(&app, "ana").await;
    let problem = connection["words"].as_str().unwrap();
    assert!(problem.contains("can't be used"), "{problem}");
    assert_eq!(connection["address"], json!(null));
    let answer = replace_at(&app, NEW_TOKEN, json!(canvas.server.origin)).await;
    assert!(problem.starts_with(&answer.problem()), "{problem}");
    assert_eq!(canvas.server.asked().len(), asked);
}

#[tokio::test]
async fn an_entry_that_is_not_whole_counts_as_missing() {
    let (app, canvas) = start_connected().await;
    let app = app.close().open();
    let asked = canvas.server.asked().len();
    let origin = &canvas.server.origin;
    for entry in [
        TOKEN_OF_SAM.to_owned(),
        format!("{origin}\nsome day\n{TOKEN_OF_SAM}"),
        format!("{origin}\n2026-11-05\nzq"),
    ] {
        plant_entry(&app, &entry);
        let error = app.engine.open_canvas(app.owner("ana")).await.err();
        let error = error.unwrap();
        assert_eq!(error.code, ErrorCode::LoginRefused);
        assert!(error.message.contains("missing on this PC"));
    }
    assert_eq!(canvas.server.asked().len(), asked);
    // Else the log would hide these two letters everywhere.
    assert_eq!(scrub("a zq b"), "a zq b");
}

#[tokio::test]
async fn a_store_that_windows_does_not_open_is_told_beside_the_connection() {
    let (app, canvas) = start_connected().await;
    let entry = Entry::new(app.owner("ana").as_str(), "canvas_token").unwrap();
    let credential: &mock::Cred = entry.as_any().downcast_ref().unwrap();
    let close_once = || credential.set_error(Error::NoStorageAccess("made up".into()));
    let asked = canvas.server.asked().len();
    close_once();
    let answer = replace(&app, NEW_TOKEN).await;
    assert!(answer.problem().starts_with("Windows didn't open"));
    assert_eq!(canvas.server.asked().len(), asked);
    close_once();
    let connection = read_connection(&app, "ana").await;
    let problem = connection["words"].as_str().unwrap();
    assert!(problem.contains("Windows didn't open"), "{problem}");
    // Another token wouldn't help.
    assert_eq!(connection["needs_token"], false);
    assert_eq!(connection["address"]["host"], "127.0.0.1");
}

#[tokio::test]
async fn a_pc_that_goes_off_while_connecting_can_connect_again() {
    let (app, canvas, _) = start().await;
    stop_after(app.home(), 1);
    let answer = connect(&app, &canvas, "ana", TOKEN_OF_KIM).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(read_connection(&app, "ana").await, json!(null));
    let answer = connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(read_token(&app, "ana").await.as_deref(), Some(TOKEN_OF_SAM));
}

#[tokio::test]
async fn a_connection_has_one_source_for_everybody() {
    let (app, _canvas) = start_connected().await;
    let owner = app.owner("ana");
    let first = app.engine.open_canvas(owner).await.unwrap();
    let second = app.engine.open_canvas(owner).await.unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    let other = app.engine.open_canvas(app.owner("ben")).await;
    assert_eq!(other.err().unwrap().code, ErrorCode::NotFound);
}

#[tokio::test]
async fn without_a_connection_there_is_no_token_to_replace() {
    let (app, canvas, _) = start().await;
    let answer = replace(&app, TOKEN_OF_SAM).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert!(canvas.server.asked().is_empty());
    assert_eq!(read_token(&app, "ana").await, None);
}

#[tokio::test]
async fn an_answer_to_the_old_token_is_no_refusal_of_the_new_one() {
    let (app, canvas) = start_connected().await;
    let owner = app.owner("ana").clone();
    let old = app.engine.open_canvas(&owner).await.unwrap();
    // Canvas takes the old token away while a question with it is under way.
    canvas.change(|state| state.logins.remove(TOKEN_OF_SAM));
    let refused = old.who_am_i().await.err().unwrap();
    assert_eq!(refused.code, ErrorCode::LoginRefused);
    replace(&app, NEW_TOKEN).await;

    let save = |source, problem| app.engine.save_canvas_answer(&owner, source, problem);
    save(&old, Some(refused.code)).await.unwrap();
    assert_eq!(read_connection(&app, "ana").await["state"], "working");

    let new = app.engine.open_canvas(&owner).await.unwrap();
    save(&new, Some(refused.code)).await.unwrap();
    assert_eq!(read_connection(&app, "ana").await["state"], "expired");
    app.move_clock("2026-10-06T13:00:00Z");
    save(&new, None).await.unwrap();
    let connection = read_connection(&app, "ana").await;
    assert_eq!(connection["state"], "working");
}
