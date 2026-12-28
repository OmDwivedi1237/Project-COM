//! What belongs to this PC and not to the data: phone access, the second folder, and paths with the name of the user.
use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Duration;

use axum::body::Body;
use axum::http::StatusCode;
use engine::backup::pending::explain_failed_restore;
use engine::core::access_guard::PhoneLogin;
use engine::core::caller::Caller;
use engine::core::database::{Database, MIGRATIONS};
use engine::core::errors::AppError;
use engine::core::owner_db::OwnerDb;
use engine::core::settings::{
    APPROVED_PHONE, PHONE_ACCESS, SECOND_BACKUP, START_WITH_WINDOWS, SYNC_MINUTES, SecondBackup,
    read_setting, save_setting,
};
use rusqlite::Connection;
use serde_json::{Value, json};
use support::files::{list_names, plant_file, write};
use support::make_test_app::{RunningApp, TestApp, TestFolder, make_test_app};
use support::phone::{HOST, approve_phone, from_phone};
use support::sources::plant_sync;

use super::refused_backups::{edit, edit_database};
use super::restore::{back_up, post, read_sync_minutes, restore};

async fn choose_second_folder(app: &RunningApp, folder: Option<&Path>) {
    let answer = post(app, "/api/backups/second-folder", json!({ "path": folder })).await;
    assert_eq!(answer.status, StatusCode::OK);
}

async fn read_second_folder(app: &RunningApp) -> Value {
    app.get("/api/settings").await.json()["backup"]["second_folder"].clone()
}

/// The old owner gave a phone access and used a second folder on the day of the backup.
async fn make_app_with_old_choices(then: &Path) -> (RunningApp, std::path::PathBuf) {
    let app = make_test_app(TestApp {
        owners: &["ana", "ben"],
        ..TestApp::default()
    })
    .await;
    for owner in ["ana", "ben"] {
        let second = Some(SecondBackup {
            folder: then.to_owned(),
            last_good_at: None,
        });
        let phone = Some(PhoneLogin {
            login: "lost-phone@example.com".into(),
            host: HOST.into(),
        });
        app.db(owner, move |db| {
            save_setting(db, &PHONE_ACCESS, &true)?;
            save_setting(db, &START_WITH_WINDOWS, &true)?;
            save_setting(db, &APPROVED_PHONE, &phone)?;
            save_setting(db, &SECOND_BACKUP, &second)
        })
        .await;
    }
    let sql = "INSERT INTO job_run (owner_id, name, last_error) SELECT id, 'made_up', 'Made up, of then.' FROM owner";
    app.open_raw().execute(sql, []).unwrap();
    let folder = back_up(&app).await;
    app.move_clock("2026-10-08T12:00:00Z");
    (app, folder)
}

/// As the first version of the app wrote it: only its tables, with the owners and their settings.
fn make_version_1(folder: &Path) {
    edit_database(folder, |file| {
        let old = file.with_extension("old");
        std::fs::rename(file, &old).unwrap();
        drop(Database::open(file, &MIGRATIONS[..1], |_| Ok(())).unwrap());
        let raw = Connection::open(file).unwrap();
        raw.execute("ATTACH ?1 AS old", [old.to_str().unwrap()])
            .unwrap();
        raw.execute_batch(
            "INSERT INTO owner SELECT * FROM old.owner; INSERT INTO setting SELECT * FROM old.setting;
             DETACH old; PRAGMA journal_mode = DELETE;",
        )
        .unwrap();
        std::fs::remove_file(old).unwrap();
    });
    edit(folder, |manifest| manifest["schema_version"] = json!(1));
}

#[tokio::test]
async fn a_backup_of_version_1_gets_the_new_tables_and_brings_back_no_phone_access() {
    let then = TestFolder::new();
    let (app, folder) = make_app_with_old_choices(then.path()).await;
    app.db("ana", |db| save_setting(db, &SYNC_MINUTES, &45))
        .await;
    make_version_1(&folder);
    let answer = restore(&app, &folder).await;
    assert_eq!(answer.status, StatusCode::OK);
    let app = app.close().open();

    assert_eq!(read_sync_minutes(&app).await, 60);
    let version = "SELECT user_version FROM pragma_user_version";
    let version: u32 = app
        .open_raw()
        .query_row(version, [], |row| row.get(0))
        .unwrap();
    assert_eq!(version as usize, MIGRATIONS.len());
    plant_sync(&app, "ana").await;
    for owner in ["ana", "ben"] {
        let read = |db: &OwnerDb| {
            let is_on = read_setting(db, &PHONE_ACCESS)?;
            Ok((is_on, read_setting(db, &APPROVED_PHONE)?.is_none()))
        };
        assert_eq!(app.db(owner, read).await, (false, true), "{owner}");
    }
}

#[tokio::test]
async fn a_restore_brings_back_no_phone_access_no_second_folder_and_no_old_problem() {
    let (then, today) = (TestFolder::new(), TestFolder::new());
    for (today, is_data_there) in [
        (Some(today.path()), true),
        (None, true),
        (Some(today.path()), false),
    ] {
        let (app, folder) = make_app_with_old_choices(then.path()).await;
        choose_second_folder(&app, today).await;
        app.db("ana", |db| save_setting(db, &START_WITH_WINDOWS, &false))
            .await;
        assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
        let app = app.close();
        if !is_data_there {
            // The student moved it away by hand.
            std::fs::rename(app.home().join("data"), app.home().join("moved")).unwrap();
        }
        let app = app.open();
        assert_eq!(read_second_folder(&app).await, json!(today));
        let starts = app.db("ana", |db| read_setting(db, &START_WITH_WINDOWS));
        assert!(!starts.await);
        for owner in ["ana", "ben"] {
            let read = |db: &OwnerDb| {
                let is_on = read_setting(db, &PHONE_ACCESS)?;
                Ok((is_on, read_setting(db, &APPROVED_PHONE)?.is_none()))
            };
            assert_eq!(app.db(owner, read).await, (false, true), "{owner}");
        }
        let left = "SELECT count(*) FROM setting WHERE key IN ('phone_access', 'approved_phone')
            OR (key = 'second_backup' AND owner_id <> ?1)";
        let owner = app.owner("ana").as_str().to_owned();
        let raw = app.open_raw();
        let left: u32 = raw.query_row(left, [owner], |row| row.get(0)).unwrap();
        assert_eq!(left, 0);
        let health = app.get("/api/health").await.json();
        assert_eq!(health["job_problems"], json!([]));

        // The last backup on this PC is the one that the restore made of the data before it. Only today's folder gets it.
        assert_eq!(health["backups"][0]["last_good_at"], "2026-10-08T12:00:00Z");
        app.move_clock("2026-10-08T14:00:00Z");
        app.run_due_jobs().await;
        let health = app.get("/api/health").await.json();
        assert_eq!(health["job_problems"], json!([]));
        let made = "study-app-backups/2026-10-08T12-00-00Z";
        assert!(!then.path().join(made).exists());
        if let Some(today) = today {
            assert!(today.join(made).exists());
        }
    }
}

#[tokio::test]
async fn a_second_folder_that_is_given_up_or_changed_during_a_backup_stays_so() {
    let other = TestFolder::new();
    for choice in [None, Some(other.path())] {
        let app = make_test_app(TestApp::default()).await;
        let place = plant_file(&app, "ana", "a.txt", b"made up").await;
        let second = TestFolder::new();
        choose_second_folder(&app, Some(second.path())).await;

        // The backup waits until it can replace this damaged file, and in the meantime the student changes their mind.
        let ours = second.path().join("study-app-backups");
        let copy = ours.join("files").join(place);
        write(&copy, b"");
        let held = OpenOptions::new().read(true).share_mode(0).open(copy);
        app.move_clock("2026-10-08T12:00:00Z");
        let change = async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let release = async {
                tokio::time::sleep(Duration::from_secs(1)).await;
                drop(held.unwrap());
            };
            tokio::join!(choose_second_folder(&app, choice), release);
        };
        tokio::join!(app.run_due_jobs(), change);
        assert!(ours.join("2026-10-08T12-00-00Z").exists()); // the backup did run at that time
        assert_eq!(read_second_folder(&app).await, json!(choice));
        if let Some(other) = choice {
            // It got a backup of its own, and isn't taken for the folder that has one already.
            assert!(!list_names(&other.join("study-app-backups")).is_empty());
        }
    }
}

#[tokio::test]
async fn a_stored_second_folder_that_is_no_drive_of_this_pc_counts_as_none() {
    let app = make_test_app(TestApp::default()).await;
    let save = |folder: &str| {
        let value = json!({ "folder": folder, "last_good_at": null }).to_string();
        let raw: Connection = app.open_raw();
        raw.execute(
            "INSERT INTO setting (owner_id, key, value) SELECT id, 'second_backup', ?1 FROM owner WHERE true
             ON CONFLICT (owner_id, key) DO UPDATE SET value = excluded.value",
            [value],
        )
        .unwrap();
    };
    for folder in [
        "\\\\server\\share",
        "//server/share",
        "\\\\?\\C:\\made up",
        "\\\\.\\C:\\made up",
        "C:made up",
        "\\made up",
        "made up",
        "C:\\made up\\..\\other",
        "",
    ] {
        save(folder);
        // Every reader asks the same function, and these two never look at the disk.
        assert_eq!(read_second_folder(&app).await, Value::Null, "{folder}");
        let ages = app.get("/api/health").await.json()["backups"].clone();
        assert_eq!(ages.as_array().unwrap().len(), 1, "{folder}");
    }
    save("Z:\\made up");
    assert_eq!(read_second_folder(&app).await, "Z:\\made up");
}

#[tokio::test]
async fn the_phone_hears_of_a_problem_without_any_path() {
    let (app, folder) = super::restore::make_app_with_backup().await;
    restore(&app, &folder).await;
    let app = app.close();
    write(&app.home().join("data.new/app.db"), &[7; 8192]);
    let app = app.open();
    let backups = app.home().join("backups");
    std::fs::rename(&backups, app.home().join("away")).unwrap();
    write(&backups, b"a file where the folder should be");
    app.move_clock("2026-10-12T12:00:00Z");
    app.run_due_jobs().await;
    let in_window = app.get("/api/health").await.json();
    let path = serde_json::to_string(&backups).unwrap();
    assert!(in_window.to_string().contains(path.trim_matches('"')));

    approve_phone(&app.engine).await.unwrap();
    let request = from_phone("GET", "/api/health").body(Body::empty());
    let answer = app.send(Caller::Phone, request.unwrap()).await;
    assert_eq!(answer.status, StatusCode::OK);
    let on_phone = answer.json();
    assert_eq!(
        on_phone["job_problems"],
        json!([{ "name": "backup", "message": "The backup has a problem. Look at Settings on your PC." }])
    );
    assert_eq!(
        on_phone["start_problem"],
        "The last start of the app had a problem. Look at it on your PC."
    );
    assert_eq!(on_phone["backups"], in_window["backups"]);
}

#[test]
fn a_full_disk_at_the_start_isnt_told_as_a_bad_backup() {
    let full = AppError::from(std::io::Error::from_raw_os_error(112));
    let words = explain_failed_restore(&full);
    assert!(words.contains("The disk is full"), "{words}");
    assert!(words.contains("your data is as it was before"), "{words}");
    assert!(!words.contains("another backup"), "{words}");
    let other = explain_failed_restore(&AppError::internal("made up"));
    assert!(other.contains("Try another backup"), "{other}");
}
