//! Deletes everything, also every entry of the made-up store of secrets, which the tests here share. So they run one
//! after the other.
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use axum::http::StatusCode;
use engine::backup::stops::{list_steps, stop_after};
use engine::core::secret::Secret;
use engine::core::secret_store::save_secret;
use engine::core::settings::{PHONE_ACCESS, SYNC_MINUTES, read_setting, save_setting};
use keyring_core::Entry;
use serde_json::{Value, json};
use support::files::{hash, link_folder, list_names, plant_file, read_tree, write};
use support::make_test_app::{Answer, RunningApp, TestApp, TestFolder, make_test_app};
use tokio::sync::Mutex;

static ONE_BY_ONE: Mutex<()> = Mutex::const_new(());

async fn post(app: &RunningApp, path: &str, body: Value) -> Answer {
    app.request("ana", "POST", path, Some(body)).await
}

/// The store is shared, so a test that counts begins with none.
fn list_secrets() -> Vec<Entry> {
    Entry::search(&Default::default()).unwrap()
}

async fn delete_everything(app: &RunningApp, with_backups: bool) -> Answer {
    let body = json!({ "word": "DELETE", "with_backups": with_backups });
    post(app, "/api/delete-everything", body).await
}

#[tokio::test]
async fn nothing_is_deleted_without_the_exact_word() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await;
    let now = app.engine.now();
    let secret = Secret::new("made-up-token-7");
    app.db("ana", move |db| {
        save_secret(db, "canvas_token", "Canvas token", &secret, now)
    })
    .await;
    let before = read_tree(app.home());
    for word in ["", "delete", "Delete", "DELETE ", "DELETE!", "YES"] {
        let answer = post(
            &app,
            "/api/delete-everything",
            json!({ "word": word, "with_backups": true }),
        )
        .await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{word}");
    }
    for body in [
        json!({}),
        json!({ "word": "DELETE" }),
        json!({ "with_backups": true }),
    ] {
        let answer = post(&app, "/api/delete-everything", body.clone()).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{body}");
    }
    assert_eq!(read_tree(app.home()), before);
    assert_eq!(app.asked.list(), [""; 0]);
    let entry = Entry::new(app.owner("ana").as_str(), "canvas_token").unwrap();
    assert_eq!(entry.get_password().unwrap(), "made-up-token-7");
}

#[tokio::test]
async fn every_secret_goes_at_once_also_one_that_no_row_names() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp {
        owners: &["ana", "ben"],
        ..TestApp::default()
    })
    .await;
    for left in list_secrets() {
        left.delete_credential().unwrap();
    }
    let now = app.engine.now();
    for owner in ["ana", "ben"] {
        let secret = Secret::new("made-up-token-8");
        app.db(owner, move |db| {
            save_secret(db, "canvas_token", "Canvas token", &secret, now)
        })
        .await;
    }
    // Left by a crash, and by an owner that a restore replaced.
    Entry::new(app.owner("ana").as_str(), "no_row")
        .unwrap()
        .set_password("made-up-9")
        .unwrap();
    Entry::new("an-owner-before", "canvas_token")
        .unwrap()
        .set_password("made-up-10")
        .unwrap();
    assert_eq!(list_secrets().len(), 4);

    assert_eq!(delete_everything(&app, false).await.status, StatusCode::OK);
    assert_eq!(list_secrets().len(), 0);
    assert_eq!(app.asked.list(), ["restart"]);
}

/// What the student put beside ours, with what is behind a link.
fn plant_own_files(home: &Path, second: &Path, outside: &Path) {
    write(&outside.join("essay.txt"), b"outside");
    for (folder, name) in [
        (home, "notes.txt"),
        (home, "backups/notes.txt"),
        (home, "backups/2020-01-01T12-00-00Z/no manifest here.txt"),
        (home, "backups/files/photo.jpg"),
        (home, "exports/notes.txt"),
        (second, "essay.txt"),
        (second, "files/essay.txt"),
        (second, "2026-10-06T12-00-00Z/manifest.json"),
        (second, "study-app-backups/notes.txt"),
        (second, "study-app-backups/files/photo.jpg"),
    ] {
        write(&folder.join(name), b"of the student");
    }
    link_folder(&home.join("backups/2020-01-02T12-00-00Z"), outside);
    link_folder(
        &second.join("study-app-backups/2020-01-02T12-00-00Z"),
        outside,
    );
    link_folder(&home.join("data/link"), outside);
}

/// Everything of the student, and with `ours` everything of the app too.
fn read_kept(folder: &Path, ours: bool) -> BTreeMap<String, Vec<u8>> {
    let is_own =
        |name: &String, bytes: &Vec<u8>| bytes == b"of the student" || name.ends_with("(link)");
    let mut files = read_tree(folder);
    files.retain(|name, bytes| !name.starts_with("data/") && (ours || is_own(name, bytes)));
    files
}

/// With `again`, the start after the first stop is stopped too, after so many steps.
async fn stop_everywhere(with_backups: bool, again: Option<usize>, expected: &[&str]) {
    for count in 1.. {
        let app = make_test_app(TestApp::default()).await;
        let (second, outside) = (TestFolder::new(), TestFolder::new());
        app.db("ana", |db| {
            save_setting(db, &SYNC_MINUTES, &30)?;
            save_setting(db, &PHONE_ACCESS, &true)
        })
        .await;
        plant_file(&app, "ana", "a.txt", b"of the app").await;
        let folder = json!({ "path": second.path() });
        assert_eq!(
            post(&app, "/api/backups/second-folder", folder)
                .await
                .status,
            StatusCode::OK
        );
        assert_eq!(
            post(&app, "/api/export", json!({})).await.status,
            StatusCode::OK
        );
        plant_own_files(app.home(), second.path(), outside.path());
        write(&app.home().join("logs/2026-10-06.log"), b"of the app");
        for left in [
            "backups/.partial-2026-01-01T12-00-00Z/app.db",
            "exports/.partial-2026-01-01T12-00-00Z/a.json",
        ] {
            write(&app.home().join(left), b"of the app");
        }
        write(
            &app.home().join("data.damaged-2026-01-01T12-00-00Z/app.db"),
            b"of the app",
        );
        let owner = app.owner("ana").clone();
        let kept = |ours| {
            (
                read_kept(&app.home().join("backups"), ours),
                read_kept(second.path(), ours),
            )
        };
        let (all, own) = (kept(true), kept(false));
        assert_ne!(all, own);

        stop_after(app.home(), count);
        delete_everything(&app, with_backups).await;
        let app = app.close();
        let is_asked_for = app.home().join("pending.json").exists();
        let was_stopped = list_steps(app.home()).len() == count;
        let first = catch_unwind(AssertUnwindSafe(|| app.try_open().unwrap()));
        let is_through = !was_stopped && first.is_ok();
        drop(first);
        let steps = list_steps(app.home());
        if let Some(again) = again {
            stop_after(app.home(), again);
            drop(catch_unwind(AssertUnwindSafe(|| app.try_open().unwrap())));
        }

        let app = app.open();
        let place = format!("stop {count}, after {:?}, then {again:?}", steps.last());
        let now = (
            read_kept(&app.home().join("backups"), true),
            read_kept(second.path(), true),
        );
        assert_eq!(
            std::fs::read(outside.path().join("essay.txt")).unwrap(),
            b"outside",
            "{place}"
        );
        if is_asked_for {
            assert_eq!(now, if with_backups { own } else { all }, "{place}");
            assert_ne!(app.owner("ana"), &owner, "{place}");
            assert_eq!(
                app.db("ana", |db| read_setting(db, &SYNC_MINUTES)).await,
                60
            );
            assert!(!app.db("ana", |db| read_setting(db, &PHONE_ACCESS)).await);
            assert_eq!(
                list_names(&app.home().join("data")),
                ["app.db", "app.db-shm", "app.db-wal"]
            );
            assert_eq!(
                list_names(&app.home().join("exports")),
                ["notes.txt"],
                "{place}"
            );
            assert_eq!(
                list_names(app.home()),
                ["backups", "data", "exports", "notes.txt"],
                "{place}"
            );
        } else {
            assert_eq!(now, all, "{place}");
            assert_eq!(app.owner("ana"), &owner, "{place}");
            assert_eq!(
                app.db("ana", |db| read_setting(db, &SYNC_MINUTES)).await,
                30
            );
        }
        if is_through {
            assert_eq!(steps, expected);
            return;
        }
    }
}

#[tokio::test]
async fn deleting_that_is_stopped_anywhere_is_finished_or_never_happened() {
    let _alone = ONE_BY_ONE.lock().await;
    let steps = [
        "secrets",
        "pending.json",
        "data",
        "exports",
        "logs",
        "pending.json deleted",
    ];
    for again in std::iter::once(None).chain((1..=4).map(Some)) {
        stop_everywhere(false, again, &steps).await;
    }
    let steps = [
        "secrets",
        "pending.json",
        "data",
        "exports",
        "logs",
        "backups",
        "second folder",
        "pending.json deleted",
    ];
    for again in std::iter::once(None).chain((1..=6).map(Some)) {
        stop_everywhere(true, again, &steps).await;
    }
}

#[tokio::test]
async fn nothing_is_left_when_there_was_nothing_of_the_student() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await;
    let second = TestFolder::new();
    plant_file(&app, "ana", "a.txt", b"made up").await;
    post(
        &app,
        "/api/backups/second-folder",
        json!({ "path": second.path() }),
    )
    .await;
    post(&app, "/api/export", json!({})).await;
    assert_eq!(delete_everything(&app, true).await.status, StatusCode::OK);
    let app = app.close().open();
    assert!(app.engine.has_restarted_itself());
    assert_eq!(list_names(app.home()), ["data"]);
    assert_eq!(list_names(second.path()), [""; 0]);
}

#[tokio::test]
async fn copies_that_the_student_saved_stay_and_the_settings_say_where_before() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await;
    let read_copies =
        async || app.get("/api/settings").await.json()["backup"]["saved_copies"].clone();
    assert_eq!(read_copies().await, Value::Null);
    let export = post(&app, "/api/export", json!({})).await;
    assert_eq!(export.status, StatusCode::OK);
    let folder = app.home().join("exports").join("files");
    // Also with the name by which the app knows its own folders.
    for name in ["Reading.pdf", "manifest.json"] {
        write(&folder.join(name), b"with notes of the student");
    }
    assert_eq!(read_copies().await, json!(folder));
    assert_eq!(delete_everything(&app, true).await.status, StatusCode::OK);
    let app = app.close().open();
    assert_eq!(list_names(&app.home().join("exports")), ["files"]);
    assert_eq!(list_names(&folder), ["Reading.pdf", "manifest.json"]);
}

#[tokio::test]
async fn a_second_folder_that_is_gone_is_told_before_and_after() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await;
    let drive = TestFolder::new();
    let (second, away) = (drive.path().join("second"), drive.path().join("away"));
    std::fs::create_dir(&second).unwrap();
    post(
        &app,
        "/api/backups/second-folder",
        json!({ "path": second }),
    )
    .await;

    std::fs::rename(&second, &away).unwrap();
    let answer = delete_everything(&app, true).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(
        answer.problem().starts_with("Nothing was deleted. "),
        "{}",
        answer.problem()
    );
    assert!(!app.home().join("pending.json").exists());

    std::fs::rename(&away, &second).unwrap();
    assert_eq!(delete_everything(&app, true).await.status, StatusCode::OK);
    std::fs::rename(&second, &away).unwrap();
    let app = app.close().open(); // starts all the same
    let problem = app.get("/api/health").await.json()["start_problem"].clone();
    let problem = problem.as_str().unwrap();
    assert!(problem.contains(second.to_str().unwrap()), "{problem}");
    assert_eq!(list_names(app.home()), ["data"]);
}

/// Names that only the app gives, so that nothing but the link itself protects them.
fn plant_files_like_ours(folder: &Path) {
    let sha256 = hash(b"behind a link");
    let owner = "7e0c7f3a-1111-4222-8333-444455556666";
    let stored = format!("files/{owner}/{}/{sha256}", &sha256[..2]);
    for name in [
        "2026-01-01T12-00-00Z/manifest.json",
        ".partial-2026-01-01T12-00-00Z/a",
        "files/a",
        &stored,
    ] {
        write(&folder.join(name), b"behind a link");
    }
}

async fn read_start_problem(app: &RunningApp) -> String {
    let problem = app.get("/api/health").await.json()["start_problem"].clone();
    problem.as_str().unwrap_or_default().to_owned()
}

#[tokio::test]
async fn nothing_behind_a_link_is_deleted_and_the_student_is_told_where_it_is() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await.close();
    let outside = TestFolder::new();
    let places = ["backups", "data", "exports", "logs"].map(|name| outside.path().join(name));
    // As when somebody moves the data to a larger drive.
    std::fs::rename(app.home().join("data"), &places[1]).unwrap();
    for place in &places {
        plant_files_like_ours(place);
        link_folder(&app.home().join(place.file_name().unwrap()), place);
    }
    let app = app.open();
    let owner = app.owner("ana").clone();
    assert_eq!(delete_everything(&app, true).await.status, StatusCode::OK);
    let app = app.close();
    let before = read_tree(outside.path());
    assert_eq!(
        before
            .keys()
            .filter(|name| name.contains("files/7e0c"))
            .count(),
        4
    );
    let app = app.open();
    assert_eq!(read_tree(outside.path()), before);
    assert_ne!(app.owner("ana"), &owner);
    let problem = read_start_problem(&app).await;
    for place in &places {
        assert!(problem.contains(place.to_str().unwrap()), "{problem}");
    }
}

#[tokio::test]
async fn a_second_folder_that_becomes_a_link_is_left_alone_and_told() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await;
    let (second, outside) = (TestFolder::new(), TestFolder::new());
    let folder = json!({ "path": second.path() });
    post(&app, "/api/backups/second-folder", folder).await;
    assert_eq!(delete_everything(&app, true).await.status, StatusCode::OK);
    let ours = second.path().join("study-app-backups");
    std::fs::remove_dir_all(&ours).unwrap();
    plant_files_like_ours(outside.path());
    link_folder(&ours, outside.path());
    let before = read_tree(outside.path());
    let app = app.close().open();
    assert_eq!(read_tree(outside.path()), before);
    let problem = read_start_problem(&app).await;
    assert!(
        problem.contains(second.path().to_str().unwrap()),
        "{problem}"
    );
}

#[tokio::test]
async fn a_backup_that_the_student_renamed_is_deleted_with_the_others() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await;
    plant_file(&app, "ana", "a.txt", b"made up").await;
    post(&app, "/api/backups/now", json!({})).await;
    let backups = app.home().join("backups");
    let renamed = backups.join("before the exam");
    std::fs::rename(backups.join("2026-10-06T12-00-00Z"), renamed).unwrap();
    assert_eq!(delete_everything(&app, true).await.status, StatusCode::OK);
    assert_eq!(list_names(app.close().open().home()), ["data"]);
}

#[tokio::test]
async fn a_deletion_that_fails_says_what_is_gone_and_what_is_still_there() {
    let _alone = ONE_BY_ONE.lock().await;
    let app = make_test_app(TestApp::default()).await;
    let entry = Entry::new(app.owner("ana").as_str(), "canvas_token").unwrap();
    entry.set_password("made-up-11").unwrap();
    let mock: &keyring_core::mock::Cred = entry.as_any().downcast_ref().unwrap();
    mock.set_error(keyring_core::Error::Invalid("made".into(), "up".into()));
    let problem = delete_everything(&app, false).await.problem();
    assert!(
        problem.starts_with(
            "Your courses and files are still there. Some passwords and tokens may be gone. "
        ),
        "{problem}"
    );

    // Nothing can be written where the note for the next start should be.
    std::fs::create_dir(app.home().join("pending.partial")).unwrap();
    let problem = delete_everything(&app, false).await.problem();
    assert!(
        problem.starts_with(
            "Your courses and files are still there, but the passwords and tokens are gone. "
        ),
        "{problem}"
    );
    assert_eq!(app.asked.list(), [""; 0]);
    let owner = app.owner("ana").clone();
    assert_eq!(app.close().open().owner("ana"), &owner);
}
