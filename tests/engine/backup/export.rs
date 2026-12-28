use std::sync::atomic::Ordering;

use axum::http::StatusCode;
use engine::backup::stops::{list_steps, stop_after};
use engine::core::secret::Secret;
use engine::core::secret_store::save_secret;
use engine::core::settings::{SYNC_MINUTES, save_setting};
use serde_json::{Value, json};
use support::files::{link_folder, list_names, plant_file, read_tables, read_tree};
use support::make_test_app::{Answer, RunningApp, TestApp, TestFolder, make_test_app};

const STAMP: &str = "2026-10-06T12-00-00Z";

async fn export(app: &RunningApp) -> Answer {
    app.request("ana", "POST", "/api/export", Some(json!({})))
        .await
}

#[tokio::test]
async fn an_export_has_one_json_file_for_each_table_and_only_what_belongs_to_the_owner() {
    let app = make_test_app(TestApp {
        owners: &["ana", "ben"],
        ..TestApp::default()
    })
    .await;
    let now = app.engine.now();
    let secret = Secret::new("made-up-token-in-no-export");
    app.db("ana", move |db| {
        save_setting(db, &SYNC_MINUTES, &30)?;
        save_secret(db, "canvas_token", "Canvas token", &secret, now)
    })
    .await;
    app.db("ben", |db| save_setting(db, &SYNC_MINUTES, &45))
        .await;
    plant_file(&app, "ana", "Syllabus.txt", b"of ana").await;
    plant_file(&app, "ben", "Private.txt", b"of ben").await;
    app.open_raw()
        .execute_batch("CREATE TABLE odd (owner_id TEXT, a REAL, b BLOB, c TEXT)")
        .unwrap();
    let odd = "INSERT INTO odd VALUES (:owner_id, 0.5, x'00ff', NULL)";
    app.db("ana", move |db| db.run(odd, json!({}))).await;

    let answer = export(&app).await;
    assert_eq!(
        answer.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&answer.body)
    );
    let folder = app.home().join("exports").join(STAMP);
    assert_eq!(
        answer.json(),
        json!({ "folder": folder, "missing_files": 0 })
    );
    let files = read_tree(&folder);
    let names: Vec<_> = files.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "activity.json",
            "connection.json",
            "course.json",
            "files/0001 Syllabus.txt",
            "job_run.json",
            "manifest.json",
            "odd.json",
            "owner.json",
            "record_change.json",
            "secret_name.json",
            "setting.json",
            "source.json",
            "source_record.json",
            "stored_file.json",
            "sync_part.json",
            "sync_run.json",
        ]
    );
    let read = |name: &str| -> Value { serde_json::from_slice(&files[name]).unwrap() };
    let ana = app.owner("ana").as_str();
    assert_eq!(
        read("setting.json"),
        json!([{ "owner_id": ana, "key": "sync_minutes", "value": "30" }])
    );
    assert_eq!(
        read("owner.json"),
        json!([{ "id": ana, "label": "Me", "created_at": "2026-10-06T12:00:00Z" }])
    );
    assert_eq!(
        read("odd.json"),
        json!([{ "owner_id": ana, "a": 0.5, "b": "00ff", "c": null }])
    );
    assert_eq!(read("activity.json"), json!([]));
    assert_eq!(files["files/0001 Syllabus.txt"], b"of ana");
    let manifest = read("manifest.json");
    assert_eq!(manifest["files"][0]["name"], "0001 Syllabus.txt");
    assert_eq!(
        manifest["files"][0]["sha256"],
        read("stored_file.json")[0]["sha256"]
    );

    for (name, bytes) in &files {
        let text = String::from_utf8_lossy(bytes);
        for hidden in [
            "made-up-token-in-no-export",
            app.owner("ben").as_str(),
            "of ben",
        ] {
            assert!(!text.contains(hidden), "{name}: {hidden}");
        }
    }
    let answer = app
        .request(
            "ana",
            "POST",
            "/api/open",
            Some(json!({ "folder": "exports" })),
        )
        .await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn names_of_files_come_from_outside_and_never_leave_the_folder() {
    let app = make_test_app(TestApp::default()).await;
    let long = format!("{}.pdf", "ü".repeat(300));
    let wanted = [
        ("..\\..\\up.txt", "_.._up.txt"),
        ("../../up.txt", "_.._up.txt"),
        ("C:\\Windows\\win.ini", "C__Windows_win.ini_"),
        ("CON", "_CON"),
        ("a:b?*<>|\".pdf", "a_b______.pdf"),
        ("same.txt", "same.txt"),
        ("SAME.txt", "SAME.txt"),
        ("dots and spaces. . ", "dots and spaces"),
        ("", "file"),
        ("nul.tar.gz", "_nul.tar.gz"),
        ("Com\u{b9} .txt", "_Com\u{b9} .txt"),
        ("Console.txt", "Console.txt"),
        ("COM.txt", "COM.txt"),
        ("lpt10.txt", "lpt10.txt"),
        // Explorer itself reads these when the folder opens.
        ("desktop.ini", "desktop.ini_"),
        ("Course.Website", "Course.Website_"),
        ("a.theme", "a.theme_"),
        ("arabic\u{61c}fdp.exe", "arabic_fdp.exe"),
        ("line\r\nbreak\u{0}.txt", "line__break_.txt"),
        ("backwards\u{202e}fdp.exe", "backwards_fdp.exe"),
        (long.as_str(), ""),
    ];
    for (index, (name, _)) in wanted.iter().enumerate() {
        plant_file(&app, "ana", name, format!("number {index}").as_bytes()).await;
    }
    assert_eq!(export(&app).await.status, StatusCode::OK);
    let folder = app.home().join("exports").join(STAMP);
    let files = read_tree(&folder.join("files"));
    assert_eq!(files.len(), wanted.len());
    let marked = app.asked.list().into_iter();
    let marked = marked.filter(|it| it.starts_with("mark "));
    assert_eq!(marked.count(), wanted.len());
    for (index, (name, safe)) in wanted.iter().enumerate() {
        let content = format!("number {index}").into_bytes();
        let (found, _) = files.iter().find(|(_, bytes)| **bytes == content).unwrap();
        let (number, found) = found.split_once(' ').unwrap();
        assert!(
            number.len() == 4 && number.parse::<u32>().is_ok(),
            "{number}"
        );
        if *name == long {
            assert!(
                found.ends_with("ü.pdf") && found.chars().count() <= 120,
                "{found}"
            );
        } else {
            assert_eq!(found, *safe, "{name}");
        }
    }
    assert_eq!(list_names(app.home()), ["data", "exports"]);
}

#[tokio::test]
async fn a_file_that_is_gone_is_counted_and_the_rest_is_exported() {
    let app = make_test_app(TestApp::default()).await;
    let gone = plant_file(&app, "ana", "a.txt", b"gone").await;
    plant_file(&app, "ana", "b.txt", b"there").await;
    std::fs::remove_file(app.home().join("data/files").join(gone)).unwrap();
    assert_eq!(export(&app).await.json()["missing_files"], 1);
    let files = read_tree(&app.home().join("exports").join(STAMP).join("files"));
    assert_eq!(files.into_values().collect::<Vec<_>>(), [b"there"]);
}

#[tokio::test]
async fn a_file_that_windows_can_not_mark_as_a_download_is_left_out_and_counted() {
    let app = make_test_app(TestApp::default()).await;
    plant_file(&app, "ana", "a.txt", b"made up").await;
    app.asked.refuses_marks.store(true, Ordering::Relaxed);
    assert_eq!(export(&app).await.json()["missing_files"], 1);
    let folder = app.home().join("exports").join(STAMP);
    assert!(folder.join("manifest.json").is_file());
    assert!(read_tree(&folder.join("files")).is_empty());
}

#[tokio::test]
async fn an_export_that_was_cut_off_anywhere_is_never_taken_for_a_whole_one() {
    for count in 1.. {
        let app = make_test_app(TestApp::default()).await;
        plant_file(&app, "ana", "a.txt", b"made up").await;
        stop_after(app.home(), count);
        if export(&app).await.status == StatusCode::OK {
            let steps = ["partial folder", "tables", "files", "manifest", "rename"];
            assert_eq!(list_steps(app.home()), steps);
            break;
        }
        app.move_clock("2026-10-06T13:00:00Z");
        assert_eq!(export(&app).await.status, StatusCode::OK);
        let names = list_names(&app.home().join("exports"));
        assert!(
            !names.iter().any(|name| name.starts_with('.')),
            "stop {count}: {names:?}"
        );
        // Each table, the file and the manifest.
        let whole = read_tables(&app.home().join("data/app.db")).len() + 2;
        for name in names {
            assert_eq!(
                read_tree(&app.home().join("exports").join(name)).len(),
                whole,
                "stop {count}"
            );
        }
    }
}

#[tokio::test]
async fn an_export_doesnt_follow_a_link() {
    let app = make_test_app(TestApp::default()).await;
    let outside = TestFolder::new();
    link_folder(&app.home().join("exports"), outside.path());
    let answer = export(&app).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        answer.problem().starts_with("The export didn't work. "),
        "{}",
        answer.problem()
    );
    assert_eq!(list_names(outside.path()), [""; 0]);
}

#[tokio::test]
async fn a_table_whose_name_is_a_path_is_never_the_name_of_a_file() {
    let app = make_test_app(TestApp::default()).await;
    app.open_raw()
        .execute_batch("CREATE TABLE \"../../made_up\" (owner_id TEXT)")
        .unwrap();
    let answer = export(&app).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(list_names(app.home()), ["data", "exports"]);
    assert_eq!(list_names(&app.home().join("exports")), [""; 0]);
}
