use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use engine::backup::stops::{list_steps, stop_after};
use engine::core::activity::{Activity, Actor, record_activity};
use engine::core::errors::explain_start_failure;
use engine::core::secret::Secret;
use engine::core::secret_store::save_secret;
use engine::core::settings::{PHONE_ACCESS, SYNC_MINUTES, read_setting, save_setting};
use keyring_core::Entry;
use rusqlite::Connection;
use rusqlite::types::Value as SqlValue;
use serde_json::{Value, json};
use support::files::{list_names, plant_file, read_tables, read_tree, write};
use support::make_test_app::{Answer, RunningApp, TestApp, make_test_app};
use support::sources::plant_sync;

pub async fn post(app: &RunningApp, path: &str, body: Value) -> Answer {
    app.request("ana", "POST", path, Some(body)).await
}

pub async fn back_up(app: &RunningApp) -> PathBuf {
    let answer = post(app, "/api/backups/now", json!({})).await;
    assert_eq!(
        answer.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&answer.body)
    );
    let stamp = app.engine.now().to_string().replace(':', "-");
    app.home().join("backups").join(stamp)
}

pub async fn restore(app: &RunningApp, folder: &Path) -> Answer {
    post(app, "/api/backups/restore", json!({ "path": folder })).await
}

pub async fn read_sync_minutes(app: &RunningApp) -> u32 {
    app.db("ana", |db| read_setting(db, &SYNC_MINUTES)).await
}

/// An app with 30 minutes, phone access and one file in its backup, and 45 minutes, no access and another file now.
pub async fn make_app_with_backup() -> (RunningApp, PathBuf) {
    let app = make_test_app(TestApp::default()).await;
    app.db("ana", |db| {
        save_setting(db, &PHONE_ACCESS, &true)?;
        save_setting(db, &SYNC_MINUTES, &30)
    })
    .await;
    plant_file(&app, "ana", "then.txt", b"then").await;
    let folder = back_up(&app).await;
    app.move_clock("2026-10-08T12:00:00Z");
    app.db("ana", |db| {
        save_setting(db, &PHONE_ACCESS, &false)?;
        save_setting(db, &SYNC_MINUTES, &45)
    })
    .await;
    plant_file(&app, "ana", "now.txt", b"now").await;
    (app, folder)
}

fn read_stored(home: &Path) -> Vec<Vec<u8>> {
    let mut files: Vec<_> = read_tree(&home.join("data/files")).into_values().collect();
    files.sort();
    files
}

/// Proof for part 9 of the PRD: everything moves to another PC with a copy of the folder.
#[tokio::test]
async fn a_backup_restored_into_another_data_folder_brings_back_every_table_and_file() {
    let old = make_test_app(TestApp {
        owners: &["ana", "ben"],
        ..TestApp::default()
    })
    .await;
    let now = old.engine.now();
    for owner in ["ana", "ben"] {
        let secret = Secret::new(format!("made-up-token-of-{owner}"));
        old.db(owner, move |db| {
            save_setting(db, &SYNC_MINUTES, &30)?;
            save_secret(db, "canvas_token", "Canvas token", &secret, now)?;
            let activity = Activity {
                actor: Actor::User,
                area: "courses",
                kind: "made_up",
                summary: "Made up: ü, \"quotes\"".into(),
                reason: "You asked for it".into(),
                undo: Some(json!({ "a": [1, null] })),
            };
            record_activity(db, activity, now).map(drop)
        })
        .await;
        plant_file(&old, owner, "a.txt", format!("file of {owner}").as_bytes()).await;
        plant_sync(&old, owner).await;
    }
    let folder = back_up(&old).await;
    let backed_up = read_tables(&folder.join("app.db"));
    assert!(
        backed_up
            .iter()
            .all(|(table, rows)| !rows.is_empty() || table == "job_run")
    );

    let new = make_test_app(TestApp {
        now: "2026-10-09T08:00:00Z",
        ..TestApp::default()
    })
    .await;
    let answer = restore(&new, &folder).await;
    assert_eq!(
        answer.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&answer.body)
    );
    assert_eq!(new.asked.list(), ["restart"]);
    // The other PC has none of the secrets.
    for owner in ["ana", "ben"] {
        let entry = Entry::new(old.owner(owner).as_str(), "canvas_token").unwrap();
        entry.delete_credential().unwrap();
    }
    let new = new.close().open();
    assert_eq!(new.owner("ana"), old.owner("ana"));

    let mut restored = read_tables(&new.home().join("data/app.db"));
    let text = |text: &str| SqlValue::Text(text.to_owned());
    let settings = restored.get_mut("setting").unwrap();
    // What is true for this PC: the restore for both owners, and its own last backup, second folder and start.
    let of_this_pc = [
        "restored_at",
        "last_backup_at",
        "second_backup",
        "start_with_windows",
    ]
    .map(text);
    let (mut added, rest): (Vec<_>, Vec<_>) = std::mem::take(settings)
        .into_iter()
        .partition(|row| of_this_pc.contains(&row[1]));
    *settings = rest;
    added.retain(|row| row[2] != text("null") && row[2] != text("true"));
    assert_eq!(added.len(), 3);
    let now = text("\"2026-10-09T08:00:00Z\"");
    assert!(added.iter().all(|row| row[2] == now));
    assert_eq!(restored, backed_up);
    assert_eq!(
        read_tree(&new.home().join("data/files")),
        read_tree(&old.home().join("data/files"))
    );

    let settings = new.get("/api/settings").await.json();
    assert_eq!(
        settings["backup"]["missing_secrets"],
        json!(["Canvas token"])
    );
    assert_eq!(settings["backup"]["restored_at"], "2026-10-09T08:00:00Z");
    assert!(new.engine.has_restarted_itself());
}

#[tokio::test]
async fn a_problem_with_canvas_from_the_day_of_the_backup_is_not_restored() {
    let app = make_test_app(TestApp::default()).await;
    plant_sync(&app, "ana").await;
    let sql = "UPDATE connection SET last_problem = 'different_canvas_user'";
    app.open_raw().execute_batch(sql).unwrap();
    let folder = back_up(&app).await;
    assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
    let app = app.close().open();
    let problem = "SELECT last_problem FROM connection";
    let problem = app
        .open_raw()
        .query_row(problem, [], |row| row.get::<_, Option<String>>(0));
    assert_eq!(problem, Ok(None));
}

#[tokio::test]
async fn the_data_of_now_is_a_backup_after_a_restore_and_no_old_one_was_deleted_for_it() {
    let app = make_test_app(TestApp::default()).await;
    app.db("ana", |db| save_setting(db, &SYNC_MINUTES, &30))
        .await;
    let oldest = back_up(&app).await;
    for day in 7..=19 {
        app.move_clock(&format!("2026-10-{day:02}T12:00:00Z"));
        back_up(&app).await;
    }
    app.db("ana", |db| save_setting(db, &SYNC_MINUTES, &45))
        .await;
    app.move_clock("2026-10-19T13:00:00Z");
    assert_eq!(restore(&app, &oldest).await.status, StatusCode::OK);
    let app = app.close().open();
    assert_eq!(read_sync_minutes(&app).await, 30);
    assert_eq!(list_names(&app.home().join("backups")).len(), 15);

    let safety = app.home().join("backups/2026-10-19T13-00-00Z");
    assert_eq!(restore(&app, &safety).await.status, StatusCode::OK);
    assert_eq!(read_sync_minutes(&app.close().open()).await, 45);
}

#[tokio::test]
async fn nothing_else_begins_while_the_app_is_about_to_restart() {
    let (app, folder) = make_app_with_backup().await;
    assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
    assert_eq!(restore(&app, &folder).await.status, StatusCode::CONFLICT);
    assert_eq!(
        post(&app, "/api/backups/now", json!({})).await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        post(&app, "/api/export", json!({})).await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(app.asked.list(), ["restart"]);
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Works,
    /// The restored data can't be opened.
    Fails,
    /// The backup of the data from before is missing a file.
    KeepsOld,
}

/// Stops at every step, also at those of the next start, and starts again after it. With `again`, that start is stopped
/// too, after so many steps.
async fn stop_everywhere(kind: Kind, again: Option<usize>, expected: &[&str]) {
    let is_broken = kind == Kind::Fails;
    for count in 1.. {
        let (app, folder) = make_app_with_backup().await;
        let mut old_files = vec![b"now".to_vec(), b"then".to_vec()];
        if kind == Kind::KeepsOld {
            let files = app.home().join("data/files");
            let place = read_tree(&files).into_iter().find(|(_, it)| it == b"now");
            std::fs::write(files.join(place.unwrap().0), b"changed").unwrap();
            old_files[0] = b"changed".to_vec();
        }
        stop_after(app.home(), count);
        restore(&app, &folder).await;
        let app = app.close();
        let is_asked_for = app.home().join("pending.json").exists();
        if is_broken && is_asked_for {
            write(&app.home().join("data.new/app.db"), &[7; 8192]);
        }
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
        let (minutes, files) = if is_asked_for && !is_broken {
            (30, vec![b"then".to_vec()])
        } else {
            (45, old_files.clone())
        };
        assert_eq!(read_sync_minutes(&app).await, minutes, "{place}");
        assert_eq!(read_stored(app.home()), files, "{place}");
        let has_phone = app.db("ana", |db| read_setting(db, &PHONE_ACCESS)).await;
        assert!(!has_phone, "{place}");
        let kept = "data.damaged-2026-10-08T12-00-00Z";
        if is_asked_for && kind == Kind::KeepsOld {
            assert_eq!(list_names(app.home()), ["backups", "data", kept], "{place}");
            let kept = read_tree(&app.home().join(kept));
            assert!(
                old_files
                    .iter()
                    .all(|old| kept.values().any(|it| it == old))
            );
        } else {
            assert_eq!(list_names(app.home()), ["backups", "data"], "{place}");
        }
        if is_through {
            assert_eq!(steps, expected);
            return;
        }
    }
}

const PREPARED: [&str; 11] = [
    "checked",
    "database of data.new",
    "partial folder",
    "database",
    "files",
    "manifest",
    "rename",
    "safety backup",
    "choices of this PC",
    "data.new",
    "pending.json",
];

#[tokio::test]
async fn a_restore_that_is_stopped_anywhere_is_finished_or_never_happened() {
    let started = [
        "data to data.old",
        "data.new to data",
        "opened",
        "data.old to data.gone",
        "data.gone deleted",
        "pending.json deleted",
    ];
    for again in std::iter::once(None).chain((1..=started.len()).map(Some)) {
        stop_everywhere(Kind::Works, again, &[&PREPARED[..], &started].concat()).await;
    }
}

#[tokio::test]
async fn a_restore_that_keeps_the_old_data_can_be_stopped_anywhere_too() {
    let started = [
        "data to data.old",
        "data.new to data",
        "opened",
        "data.old put aside",
        "data.gone deleted",
        "pending.json deleted",
    ];
    for again in std::iter::once(None).chain((1..=started.len()).map(Some)) {
        stop_everywhere(Kind::KeepsOld, again, &[&PREPARED[..], &started].concat()).await;
    }
}

#[tokio::test]
async fn a_restore_that_fails_and_is_stopped_anywhere_gives_the_old_data_back() {
    let started = [
        "data to data.old",
        "data.new to data",
        "not opened",
        "data to data.bad",
        "data.old to data",
        "data.bad deleted",
        "pending.json deleted",
    ];
    for again in std::iter::once(None).chain((1..=started.len()).map(Some)) {
        stop_everywhere(Kind::Fails, again, &[&PREPARED[..], &started].concat()).await;
    }
}

#[tokio::test]
async fn a_backup_that_cant_be_opened_gives_the_old_data_back_and_says_so() {
    let break_file = |home: &Path| write(&home.join("data.new/app.db"), &[7; 8192]);
    let break_by_absence =
        |home: &Path| std::fs::remove_file(home.join("data.new/app.db")).unwrap();
    for break_it in [break_file as fn(&Path), break_by_absence] {
        let (app, folder) = make_app_with_backup().await;
        restore(&app, &folder).await;
        let app = app.close();
        break_it(app.home());
        let app = app.open();
        assert_eq!(read_sync_minutes(&app).await, 45);
        assert!(app.engine.has_restarted_itself());
        let problem = app.get("/api/health").await.json()["start_problem"].clone();
        let problem = problem.as_str().unwrap().to_owned();
        assert!(
            problem.contains("your data is as it was before"),
            "{problem}"
        );

        let app = app.close().open();
        assert_eq!(
            app.get("/api/health").await.json()["start_problem"],
            Value::Null
        );
        assert!(!app.engine.has_restarted_itself());
    }
}

#[tokio::test]
async fn a_folder_that_somebody_else_holds_is_tried_for_ten_seconds() {
    let (app, folder) = make_app_with_backup().await;
    restore(&app, &folder).await;
    let app = app.close();
    let hold = || std::fs::File::open(app.home().join("data/app.db")).unwrap();

    let scanner = hold();
    let started = Instant::now();
    let error = app.try_open().err().unwrap();
    assert!(started.elapsed() > Duration::from_secs(9));
    let words = explain_start_failure(&error, app.home());
    assert!(words.contains("another program is using it"), "{words}");
    drop(scanner);

    let scanner = hold();
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        drop(scanner);
    });
    let app = app.open();
    release.join().unwrap();
    assert_eq!(read_sync_minutes(&app).await, 30);
}

#[tokio::test]
async fn a_folder_data_old_that_the_app_didnt_expect_is_never_deleted() {
    let (app, folder) = make_app_with_backup().await;
    let unknown = app.home().join("data.old/app.db");
    write(&unknown, b"perhaps the only copy");
    let answer = restore(&app, &folder).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert!(
        answer.problem().contains("data.old"),
        "{}",
        answer.problem()
    );
    let app = app.close().open();
    assert_eq!(std::fs::read(unknown).unwrap(), b"perhaps the only copy");
    assert_eq!(read_sync_minutes(&app).await, 45);
}

#[tokio::test]
async fn a_pending_file_that_nobody_can_read_stops_the_start_and_deletes_nothing() {
    let (app, _) = make_app_with_backup().await;
    let app = app.close();
    let before = read_tree(app.home());
    let pending = app.home().join("pending.json");
    for text in ["", "{", "{\"do\":\"dance\"}"] {
        write(&pending, text.as_bytes());
        let words = explain_start_failure(&app.try_open().err().unwrap(), app.home());
        assert!(words.contains("pending.json"), "{words}");
        std::fs::remove_file(&pending).unwrap();
        assert_eq!(read_tree(app.home()), before);
    }
}

#[tokio::test]
async fn damaged_data_can_be_replaced_and_is_kept_beside_it() {
    let (app, folder) = make_app_with_backup().await;
    let app = app.close();
    let file = app.home().join("data/app.db");
    let find_page = "SELECT rootpage, (SELECT page_size FROM pragma_page_size) FROM sqlite_master WHERE name = 'activity'";
    let (page, size): (u32, u32) = Connection::open(&file)
        .unwrap()
        .query_row(find_page, [], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap();
    let (page, size) = (page as usize, size as usize);
    let mut bytes = std::fs::read(&file).unwrap();
    bytes[(page - 1) * size..page * size].fill(7);
    std::fs::write(&file, &bytes).unwrap();

    let app = app.open();
    let answer = post(&app, "/api/backups/now", json!({})).await;
    assert!(answer.problem().contains("damaged"), "{}", answer.problem());
    let answer = restore(&app, &folder).await;
    assert_eq!(
        answer.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&answer.body)
    );
    let app = app.close().open();
    assert_eq!(read_sync_minutes(&app).await, 30);
    let kept = "data.damaged-2026-10-08T12-00-00Z";
    assert_eq!(list_names(app.home()), ["backups", "data", kept]);
    assert!(app.home().join(kept).join("app.db").exists());
}
