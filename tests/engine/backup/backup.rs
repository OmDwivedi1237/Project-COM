use std::path::{Path, PathBuf};

use axum::http::StatusCode;
use engine::backup::backup::copy_before_migration;
use engine::backup::stops::{list_steps, stop_after};
use engine::core::errors::explain_start_failure;
use engine::core::secret::Secret;
use engine::core::secret_store::save_secret;
use engine::core::settings::{SYNC_MINUTES, save_setting};
use serde_json::{Value, json};
use support::files::{hash, link_folder, list_names, plant_file, read_tables, read_tree, write};
use support::make_test_app::{Answer, RunningApp, TestApp, TestFolder, make_test_app};

const FIRST: &str = "2026-10-06T12-00-00Z";

async fn post(app: &RunningApp, path: &str, body: Value) -> Answer {
    app.request("ana", "POST", path, Some(body)).await
}

async fn back_up(app: &RunningApp) {
    let answer = post(app, "/api/backups/now", json!({})).await;
    assert_eq!(
        answer.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&answer.body)
    );
}

async fn choose_second_folder(app: &RunningApp, folder: &Path) -> Answer {
    post(app, "/api/backups/second-folder", json!({ "path": folder })).await
}

fn backups(app: &RunningApp) -> PathBuf {
    app.home().join("backups")
}

/// The words of the job in the status line.
async fn read_problem(app: &RunningApp) -> Option<String> {
    let health = app.get("/api/health").await.json();
    let problems = health["job_problems"].as_array().unwrap().iter();
    problems
        .filter(|problem| problem["name"] == "backup")
        .map(|problem| problem["message"].as_str().unwrap().to_owned())
        .next()
}

#[tokio::test]
async fn a_backup_holds_every_table_and_every_file_of_every_owner() {
    let app = make_test_app(TestApp {
        owners: &["ana", "ben"],
        ..TestApp::default()
    })
    .await;
    app.db("ana", |db| save_setting(db, &SYNC_MINUTES, &30))
        .await;
    app.db("ben", |db| save_setting(db, &SYNC_MINUTES, &45))
        .await;
    let of_ana = plant_file(&app, "ana", "syllabus.txt", b"made up 1").await;
    let of_ben = plant_file(&app, "ben", "syllabus.txt", b"made up 1").await;
    assert_ne!(of_ana, of_ben);
    let before = read_tables(&app.home().join("data/app.db"));
    back_up(&app).await;

    let folder = backups(&app).join(FIRST);
    assert_eq!(list_names(&folder), ["app.db", "manifest.json"]);
    let mut copy = read_tables(&folder.join("app.db"));
    // That a backup runs is written down before it is made.
    assert_eq!(copy.remove("job_run").unwrap().len(), 1);
    assert_eq!(copy.len(), before.len() - 1);
    for (table, rows) in &copy {
        assert_eq!(rows, &before[table], "{table}");
    }
    let files = read_tree(&backups(&app).join("files"));
    assert_eq!(files.len(), 2);
    assert_eq!(files[&of_ana], b"made up 1");
    assert_eq!(files[&of_ben], b"made up 1");

    let manifest: Value =
        serde_json::from_slice(&std::fs::read(folder.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["format_version"], 1);
    assert_eq!(
        manifest["schema_version"],
        engine::core::database::MIGRATIONS.len()
    );
    assert_eq!(manifest["app_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["made_at"], "2026-10-06T12:00:00Z");
    assert_eq!(
        manifest["database_sha256"],
        hash(&std::fs::read(folder.join("app.db")).unwrap())
    );
    assert_eq!(manifest["files"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn no_file_of_a_backup_holds_a_secret() {
    let app = make_test_app(TestApp::default()).await;
    let now = app.engine.now();
    let secret = Secret::new("made-up-token-in-no-backup");
    app.db("ana", move |db| {
        save_secret(db, "canvas_token", "Canvas token", &secret, now)
    })
    .await;
    back_up(&app).await;
    let files = read_tree(&backups(&app));
    assert_eq!(files.len(), 2);
    for (name, bytes) in files {
        let holds = |words: &[u8]| bytes.windows(words.len()).any(|part| part == words);
        assert!(!holds(b"made-up-token-in-no-backup"), "{name}");
        assert_eq!(holds(b"canvas_token"), name.ends_with("app.db"), "{name}"); // the search does find things
    }
}

#[tokio::test]
async fn a_backup_that_was_cut_off_anywhere_is_ignored_and_the_next_one_works() {
    for count in 1.. {
        let app = make_test_app(TestApp::default()).await;
        let file = plant_file(&app, "ana", "a.txt", b"made up").await;
        stop_after(app.home(), count);
        let answer = post(&app, "/api/backups/now", json!({})).await;
        if answer.status == StatusCode::OK {
            let steps = list_steps(app.home());
            assert_eq!(
                steps,
                ["partial folder", "database", "files", "manifest", "rename"]
            );
            break;
        }
        // Whatever has the name of a backup is a whole one.
        let found = app.get("/api/backups").await.json();
        let named = list_names(&backups(&app))
            .into_iter()
            .filter(|name| name.starts_with("20"));
        assert_eq!(
            found.as_array().unwrap().len(),
            named.count(),
            "stop {count}"
        );

        app.move_clock("2026-10-06T13:01:00Z");
        back_up(&app).await;
        let names = list_names(&backups(&app));
        assert!(
            names.contains(&"2026-10-06T13-01-00Z".to_owned()),
            "stop {count}: {names:?}"
        );
        assert!(
            !names.iter().any(|name| name.starts_with('.')),
            "stop {count}: {names:?}"
        );
        assert_eq!(read_tree(&backups(&app).join("files"))[&file], b"made up");
    }
}

#[tokio::test]
async fn of_15_backups_14_stay_with_every_file_that_they_need() {
    let app = make_test_app(TestApp::default()).await;
    let first_only = plant_file(&app, "ana", "a.txt", b"in the first").await;
    let first_two = plant_file(&app, "ana", "b.txt", b"in the first two").await;
    let always = plant_file(&app, "ana", "c.txt", b"always").await;
    let forget = |place: &str| {
        let sql = "DELETE FROM stored_file WHERE owner_id = :owner_id AND sha256 = :sha256";
        let row = json!({ "sha256": place.rsplit('/').next().unwrap() });
        std::fs::remove_file(app.home().join("data/files").join(place)).unwrap();
        app.db("ana", move |db| db.run(sql, row))
    };
    for day in 1..=15 {
        app.move_clock(&format!("2026-10-{day:02}T12:00:00Z"));
        back_up(&app).await;
        match day {
            1 => assert_eq!(forget(&first_only).await, 1),
            2 => assert_eq!(forget(&first_two).await, 1),
            14 => assert_eq!(read_tree(&backups(&app).join("files")).len(), 3),
            _ => {}
        }
    }
    let names = list_names(&backups(&app));
    assert_eq!(names.len(), 15); // 14 and `files`
    assert_eq!(names[0], "2026-10-02T12-00-00Z");
    let files = read_tree(&backups(&app).join("files"));
    assert_eq!(files.into_keys().collect::<Vec<_>>(), {
        let mut kept = [first_two, always];
        kept.sort();
        kept
    });
}

#[tokio::test]
async fn while_one_backup_cant_be_read_no_file_is_deleted() {
    let app = make_test_app(TestApp::default()).await;
    let old = plant_file(&app, "ana", "a.txt", b"only in the first").await;
    back_up(&app).await;
    let sql = "DELETE FROM stored_file WHERE owner_id = :owner_id";
    app.db("ana", move |db| db.run(sql, json!({}))).await;
    // A cloud drive that hasn't fetched it yet, for example.
    let manifest = backups(&app).join(FIRST).join("manifest.json");
    std::fs::write(&manifest, "").unwrap();
    app.move_clock("2026-10-07T12:00:00Z");
    back_up(&app).await;
    assert!(read_tree(&backups(&app).join("files")).contains_key(&old));
    assert!(manifest.exists());
}

#[tokio::test]
async fn a_backup_is_due_a_day_after_the_last_good_one() {
    let app = make_test_app(TestApp::default()).await;
    for (now, count) in [
        ("2026-10-06T12:00:00Z", 1),
        ("2026-10-06T12:01:00Z", 1),
        ("2026-10-07T12:00:00Z", 1),
        ("2026-10-07T12:01:00Z", 2),
        ("2026-10-12T12:00:00Z", 3), // five days off are one backup
        ("2026-09-01T12:00:00Z", 4), // the clock of the PC was wrong until now
    ] {
        app.move_clock(now);
        app.run_due_jobs().await;
        let made = list_names(&backups(&app))
            .into_iter()
            .filter(|name| name != "files");
        assert_eq!(made.count(), count, "{now}");
        assert_eq!(read_problem(&app).await, None);
    }
}

#[tokio::test]
async fn a_backup_that_failed_says_so_and_waits_an_hour() {
    let app = make_test_app(TestApp::default()).await;
    write(&backups(&app), b"a file where the folder should be");
    app.run_due_jobs().await;
    let problem = read_problem(&app).await.unwrap();
    assert!(problem.starts_with("The backup didn't work. "), "{problem}");
    assert!(problem.contains("backups"), "{problem}");

    std::fs::remove_file(backups(&app)).unwrap();
    app.move_clock("2026-10-06T13:00:00Z");
    app.run_due_jobs().await;
    assert!(!backups(&app).exists());
    app.move_clock("2026-10-06T13:00:01Z");
    app.run_due_jobs().await;
    assert!(backups(&app).exists());
    assert_eq!(read_problem(&app).await, None);
}

#[tokio::test]
async fn a_backup_that_was_asked_for_tells_its_failure_and_clears_an_old_one() {
    let app = make_test_app(TestApp::default()).await;
    write(&backups(&app), b"a file where the folder should be");
    let answer = post(&app, "/api/backups/now", json!({})).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(read_problem(&app).await, Some(answer.problem()));
    std::fs::remove_file(backups(&app)).unwrap();
    back_up(&app).await;
    assert_eq!(read_problem(&app).await, None);
}

#[tokio::test]
async fn a_stored_file_that_is_gone_or_changed_is_told_and_the_rest_is_kept() {
    let app = make_test_app(TestApp::default()).await;
    let good = plant_file(&app, "ana", "a.txt", b"good").await;
    let gone = plant_file(&app, "ana", "b.txt", b"gone").await;
    let changed = plant_file(&app, "ana", "c.txt", b"changed").await;
    let files = app.home().join("data/files");
    std::fs::remove_file(files.join(gone)).unwrap();
    std::fs::write(files.join(&changed), b"other words").unwrap();
    app.run_due_jobs().await;
    let problem = read_problem(&app).await.unwrap();
    assert_eq!(
        problem,
        "The backup was made, but 2 stored files couldn't be read, so they aren't in it. Another program may be using them. The next backup tries again. If this stays, press \"Save a copy\" at the course's files."
    );
    assert_eq!(
        read_tree(&backups(&app).join("files"))
            .into_keys()
            .collect::<Vec<_>>(),
        [good]
    );

    // It counts as a backup, or there would be one each hour until 14 of them hold a single day.
    app.move_clock("2026-10-06T14:00:00Z");
    app.run_due_jobs().await;
    assert_eq!(list_names(&backups(&app)), [FIRST, "files"]);

    std::fs::write(files.join(changed), b"changed").unwrap();
    let answer = post(&app, "/api/backups/now", json!({})).await;
    assert_eq!(
        answer.problem(),
        "The backup was made, but 1 stored file couldn't be read, so it isn't in it. Another program may be using it. The next backup tries again. If this stays, press \"Save a copy\" at the course's files."
    );
}

#[tokio::test]
async fn the_second_folder_gets_the_same_backup_beside_what_the_student_has_there() {
    let app = make_test_app(TestApp::default()).await;
    let place = plant_file(&app, "ana", "a.txt", b"made up").await;
    let second = TestFolder::new();
    write(&second.path().join("files/essay.txt"), b"of the student");
    assert_eq!(
        choose_second_folder(&app, second.path()).await.status,
        StatusCode::OK
    );

    let ours = second.path().join("study-app-backups");
    assert_eq!(list_names(&ours), [FIRST, "files"]);
    assert_eq!(read_tree(&ours), read_tree(&backups(&app)));
    assert!(read_tree(&ours).contains_key(&format!("files/{place}")));
    assert_eq!(
        std::fs::read(second.path().join("files/essay.txt")).unwrap(),
        b"of the student"
    );

    let settings = app.get("/api/settings").await.json();
    assert_eq!(settings["backup"]["second_folder"], json!(second.path()));
    assert_eq!(settings["backup"]["folder"], json!(backups(&app)));
    let answer = post(&app, "/api/backups/second-folder", json!({ "path": null })).await;
    assert_eq!(answer.status, StatusCode::OK);
    let settings = app.get("/api/settings").await.json();
    assert_eq!(settings["backup"]["second_folder"], Value::Null);
    assert_eq!(list_names(&ours), [FIRST, "files"]); // what is there stays there
}

#[tokio::test]
async fn a_second_folder_has_to_be_a_real_one_outside_the_data_of_the_app() {
    let app = make_test_app(TestApp::default()).await;
    let folder = TestFolder::new();
    let inside = app.home().join("data").join("mine");
    std::fs::create_dir_all(&inside).unwrap();
    let file = folder.path().join("file.txt");
    write(&file, b"");
    let link = folder.path().join("link");
    link_folder(&link, &inside);
    let as_text = |path: &Path| path.to_str().unwrap().to_owned();
    let around = format!(
        "{}\\..\\{}",
        as_text(folder.path()),
        as_text(&inside).rsplit_once("Temp\\").unwrap().1
    );
    for refused in [
        "\\\\server\\share".to_owned(),
        "//server/share".to_owned(),
        format!("\\\\?\\{}", as_text(folder.path())),
        format!("\\\\.\\{}", as_text(folder.path())),
        "backups".to_owned(),
        "C:backups".to_owned(),
        "\\backups".to_owned(),
        "NUL".to_owned(),
        String::new(),
        as_text(&folder.path().join("not there")),
        as_text(&file),
        as_text(app.home()),
        as_text(&inside),
        as_text(&inside).to_uppercase(),
        as_text(&link),
        around,
    ] {
        let answer = post(
            &app,
            "/api/backups/second-folder",
            json!({ "path": refused }),
        )
        .await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(answer.problem().ends_with('.'), "{refused}");
    }
    let settings = app.get("/api/settings").await.json();
    assert_eq!(settings["backup"]["second_folder"], Value::Null);
    assert_eq!(list_names(&inside), [""; 0]);

    // As Explorer copies a path.
    let quoted = format!(" \"{}\" ", as_text(folder.path()));
    let answer = post(
        &app,
        "/api/backups/second-folder",
        json!({ "path": quoted }),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn a_second_folder_that_fails_is_told_and_undoes_nothing() {
    let app = make_test_app(TestApp::default()).await;
    let second = TestFolder::new();
    assert_eq!(
        choose_second_folder(&app, second.path()).await.status,
        StatusCode::OK
    );
    let ours = second.path().join("study-app-backups");
    std::fs::remove_dir_all(&ours).unwrap();
    write(&ours, b"a file where the folder should be");

    app.move_clock("2026-10-09T12:00:00Z");
    app.run_due_jobs().await;
    let problem = read_problem(&app).await.unwrap();
    assert!(
        problem.starts_with("The backup in your second folder didn't work. "),
        "{problem}"
    );
    assert!(
        problem.contains(second.path().to_str().unwrap()),
        "{problem}"
    );
    let expected = [FIRST, "2026-10-09T12-00-00Z", "files"];
    assert_eq!(list_names(&backups(&app)).len(), 2); // no stored file, so no `files`
    assert!(
        list_names(&backups(&app))
            .iter()
            .all(|name| expected.contains(&name.as_str()))
    );
    assert_eq!(
        app.get("/api/health").await.json()["backups"],
        json!([
            { "is_second": false, "last_good_at": "2026-10-09T12:00:00Z", "is_late": false },
            { "is_second": true, "last_good_at": "2026-10-06T12:00:00Z", "is_late": true },
        ])
    );

    // The next tries are only for the second folder: the first one keeps its days.
    app.move_clock("2026-10-09T14:00:00Z");
    app.run_due_jobs().await;
    assert_eq!(list_names(&backups(&app)).len(), 2);
    std::fs::remove_file(&ours).unwrap();
    app.move_clock("2026-10-09T16:00:00Z");
    app.run_due_jobs().await;
    assert_eq!(read_problem(&app).await, None);
    assert_eq!(list_names(&ours), ["2026-10-09T12-00-00Z"]);
}

#[tokio::test]
async fn a_backup_never_leaves_its_folder_through_a_link() {
    let app = make_test_app(TestApp::default()).await;
    plant_file(&app, "ana", "a.txt", b"made up").await;
    let outside = TestFolder::new();
    std::fs::create_dir_all(backups(&app).join("files")).unwrap();
    let link = backups(&app).join("files").join(app.owner("ana").as_str());
    link_folder(&link, outside.path());
    app.run_due_jobs().await;
    let problem = read_problem(&app).await.unwrap();
    assert!(problem.contains("is a link"), "{problem}");
    assert_eq!(list_names(outside.path()), [""; 0]);

    // Old backups are deleted without following one either.
    std::fs::remove_dir(&link).unwrap();
    write(&outside.path().join("manifest.json"), b"of the student");
    link_folder(&backups(&app).join("2026-01-01T12-00-00Z"), outside.path());
    link_folder(
        &backups(&app).join(".partial-2026-01-01T12-00-00Z"),
        outside.path(),
    );
    for day in 7..=21 {
        app.move_clock(&format!("2026-10-{day:02}T12:00:00Z"));
        back_up(&app).await;
    }
    assert_eq!(list_names(outside.path()), ["manifest.json"]);
}

#[tokio::test]
async fn the_copy_before_a_migration_is_a_backup_like_any_other() {
    let app = make_test_app(TestApp::default()).await;
    let place = plant_file(&app, "ana", "a.txt", b"made up").await;
    copy_before_migration(app.home(), &app.open_raw(), app.engine.now()).unwrap();
    let found = app.get("/api/backups").await.json();
    assert_eq!(
        found,
        json!([{
            "path": backups(&app).join(FIRST),
            "made_at": "2026-10-06T12:00:00Z",
            "app_version": env!("CARGO_PKG_VERSION"),
            "is_second": false,
        }])
    );
    assert!(read_tree(&backups(&app).join("files")).contains_key(&place));
}

#[tokio::test]
async fn a_copy_before_a_migration_that_fails_says_why_the_app_didnt_start() {
    let app = make_test_app(TestApp::default()).await;
    write(&backups(&app), b"a file where the folder should be");
    let error = copy_before_migration(app.home(), &app.open_raw(), app.engine.now()).unwrap_err();
    let words = explain_start_failure(&error, app.home());
    assert!(words.contains("Nothing was changed. "), "{words}");
    assert!(words.contains(backups(&app).to_str().unwrap()), "{words}");
}
