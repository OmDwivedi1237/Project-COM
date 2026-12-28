//! Stored files that another program holds, that are damaged, or that only a renamed backup needs.
use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use engine::backup::files::explain_held;
use engine::backup::stops::{list_steps, stop_after};
use serde_json::{Value, json};
use support::files::{list_names, plant_file, read_tree, write};
use support::make_test_app::{RunningApp, TestApp, TestFolder, make_test_app};

use super::restore::{back_up, make_app_with_backup, post, read_sync_minutes, restore};

/// As a virus scanner or an editor that lets nobody else in.
fn hold(file: &Path) -> File {
    let mut open = OpenOptions::new();
    open.read(true).share_mode(0).open(file).unwrap()
}

fn find_stored(app: &RunningApp, bytes: &[u8]) -> PathBuf {
    let files = app.home().join("data/files");
    let place = read_tree(&files).into_iter().find(|(_, it)| it == bytes);
    files.join(place.unwrap().0)
}

async fn read_old_data(app: &RunningApp) -> Value {
    app.get("/api/settings").await.json()["backup"]["old_data"].clone()
}

#[tokio::test]
async fn a_restore_keeps_the_old_data_if_the_backup_of_it_is_missing_a_file() {
    for is_held in [true, false] {
        let (app, folder) = make_app_with_backup().await;
        let file = find_stored(&app, b"now");
        let held = if is_held {
            Some(hold(&file))
        } else {
            std::fs::write(&file, b"changed").unwrap();
            None
        };
        assert_eq!(read_old_data(&app).await, json!([]));
        assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
        drop(held);
        let app = app.close().open();
        assert_eq!(read_sync_minutes(&app).await, 30);

        let kept = "data.damaged-2026-10-08T12-00-00Z";
        assert_eq!(list_names(app.home()), ["backups", "data", kept]);
        let kept = app.home().join(kept);
        let place = file.strip_prefix(app.home().join("data")).unwrap();
        let expected: &[u8] = if is_held { b"now" } else { b"changed" };
        assert_eq!(std::fs::read(kept.join(place)).unwrap(), expected);
        assert_eq!(read_old_data(&app).await, json!([kept]));
        // As long as it is there.
        let app = app.close().open();
        assert_eq!(read_old_data(&app).await, json!([kept]));
        std::fs::remove_dir_all(kept).unwrap();
        assert_eq!(read_old_data(&app).await, json!([]));
    }
}

#[tokio::test]
async fn a_file_that_is_held_for_a_moment_is_in_the_backup() {
    let (app, folder) = make_app_with_backup().await;
    let held = hold(&find_stored(&app, b"now"));
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        drop(held);
    });
    assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
    release.join().unwrap();
    let app = app.close().open();
    assert_eq!(list_names(app.home()), ["backups", "data"]);
    let mut saved = read_tree(&app.home().join("backups/files")).into_values();
    assert!(saved.any(|bytes| bytes == b"now"));
}

#[tokio::test]
async fn files_that_are_held_among_the_backups_are_missing_and_are_waited_for_together() {
    let (app, _) = make_app_with_backup().await;
    back_up(&app).await;
    let files = app.home().join("backups/files");
    let places = read_tree(&files).into_keys();
    let held: Vec<_> = places.map(|place| hold(&files.join(place))).collect();
    assert_eq!(held.len(), 2);

    app.move_clock("2026-10-09T12:00:00Z");
    let started = Instant::now();
    let answer = post(&app, "/api/backups/now", json!({})).await;
    let waited = started.elapsed();
    let problem = answer.problem();
    assert!(problem.contains("The backup was made, but 2 "), "{problem}");
    assert!(waited > Duration::from_secs(9), "{waited:?}");
    assert!(waited < Duration::from_secs(15), "{waited:?}");
    drop(held);
    back_up(&app).await;
}

#[tokio::test]
async fn a_whole_file_in_the_second_folder_isnt_read_again() {
    let app = make_test_app(TestApp::default()).await;
    let place = plant_file(&app, "ana", "a.txt", b"made up").await;
    let second = TestFolder::new();
    let path = json!({ "path": second.path() });
    post(&app, "/api/backups/second-folder", path).await;
    let ours = second.path().join("study-app-backups");
    // A cloud drive would have to download it.
    let _held = hold(&ours.join("files").join(place));
    app.move_clock("2026-10-08T12:00:00Z");
    back_up(&app).await;
    assert!(ours.join("2026-10-08T12-00-00Z").exists());
}

#[tokio::test]
async fn a_damaged_file_among_the_backups_is_copied_again() {
    let app = make_test_app(TestApp::default()).await;
    let place = plant_file(&app, "ana", "a.txt", b"made up").await;
    let second = TestFolder::new();
    let path = json!({ "path": second.path() });
    let answer = post(&app, "/api/backups/second-folder", path).await;
    assert_eq!(answer.status, StatusCode::OK);
    let copies = [
        app.home().join("backups"),
        second.path().join("study-app-backups"),
    ]
    .map(|root| root.join("files").join(&place));
    for copy in &copies {
        std::fs::write(copy, b"").unwrap(); // the power went off, for example
    }
    app.move_clock("2026-10-08T12:00:00Z");
    let folder = back_up(&app).await;
    for copy in &copies {
        assert_eq!(std::fs::read(copy).unwrap(), b"made up");
    }

    std::fs::write(&copies[0], b"").unwrap();
    app.move_clock("2026-10-08T13:00:00Z");
    // The backup of now repairs the file, but the one to restore is checked before that.
    assert_eq!(restore(&app, &folder).await.status, StatusCode::BAD_REQUEST);
    back_up(&app).await;
    assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
}

#[tokio::test]
async fn a_backup_that_the_student_renamed_keeps_its_files() {
    let app = make_test_app(TestApp::default()).await;
    let place = plant_file(&app, "ana", "a.txt", b"only in the first").await;
    let folder = back_up(&app).await;
    let renamed = folder.with_file_name("before the exam");
    std::fs::rename(&folder, &renamed).unwrap();
    std::fs::remove_file(app.home().join("data/files").join(&place)).unwrap();
    let sql = "DELETE FROM stored_file WHERE owner_id = :owner_id";
    app.db("ana", move |db| db.run(sql, json!({}))).await;
    for day in 7..=22 {
        app.move_clock(&format!("2026-10-{day:02}T12:00:00Z"));
        back_up(&app).await;
    }
    assert_eq!(restore(&app, &renamed).await.status, StatusCode::OK);
    let app = app.close().open();
    let file = app.home().join("data/files").join(place);
    assert_eq!(std::fs::read(file).unwrap(), b"only in the first");
}

#[tokio::test]
async fn old_data_that_cant_be_deleted_stops_no_start_and_goes_later() {
    let (app, folder) = make_app_with_backup().await;
    restore(&app, &folder).await;
    let app = app.close();
    stop_after(app.home(), 4);
    assert!(catch_unwind(AssertUnwindSafe(|| app.try_open())).is_err());
    assert_eq!(
        list_steps(app.home()).last(),
        Some(&"data.old to data.gone")
    );

    let held = hold(&app.home().join("data.gone/app.db"));
    let app = app.open();
    assert_eq!(read_sync_minutes(&app).await, 30);
    assert_eq!(list_names(app.home()), ["backups", "data", "data.gone"]);
    // Nothing new is built on top of it, and the student is told what is in the way.
    let answer = restore(&app, &folder).await;
    assert!(
        answer.problem().contains("data.gone"),
        "{}",
        answer.problem()
    );
    assert!(!app.home().join("pending.json").exists());

    // Later starts don't wait for it.
    let app = app.close();
    let started = Instant::now();
    let app = app.open();
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(read_sync_minutes(&app).await, 30);

    drop(held);
    let app = app.close().open();
    assert_eq!(list_names(app.home()), ["backups", "data"]);
    assert_eq!(read_sync_minutes(&app).await, 30);
}

#[tokio::test]
async fn a_backup_that_cant_be_read_is_named_with_its_own_folder() {
    let (app, folder) = make_app_with_backup().await;
    let copy = TestFolder::new();
    for (path, bytes) in read_tree(folder.parent().unwrap()) {
        write(&copy.path().join(path), &bytes);
    }
    let folder = copy.path().join(folder.file_name().unwrap());
    let _held = hold(&folder.join("manifest.json"));
    let problem = restore(&app, &folder).await.problem();
    assert!(problem.starts_with("Nothing was restored. "), "{problem}");
    assert!(problem.contains(folder.to_str().unwrap()), "{problem}");
    assert!(!problem.contains(app.home().to_str().unwrap()), "{problem}");
}

#[test]
fn a_full_disk_missing_rights_and_another_program_have_words_of_their_own() {
    let explain = |code| {
        let error = std::io::Error::from_raw_os_error(code);
        explain_held(Path::new("C:\\made up"), error).message
    };
    let (sharing_violation, disk_full, access_denied, device_error) = (32, 112, 5, 1117);
    let held = explain(sharing_violation);
    assert!(held.contains("Another program is using C:\\made up"));
    let full = explain(disk_full);
    assert!(full.contains("full") && !full.contains("program"), "{full}");
    // Both reasons, because the system says the same for a folder with an open file in it.
    let denied = explain(access_denied);
    assert!(
        denied.contains("may not write") && denied.contains("another program"),
        "{denied}"
    );
    let other = explain(device_error);
    assert!(!other.contains("nother program"), "{other}");
}
