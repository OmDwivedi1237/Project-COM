//! What a restore refuses. Everything in the folder of a backup comes from outside.
use std::path::Path;

use axum::http::StatusCode;
use rusqlite::Connection;
use serde_json::{Value, json};
use support::files::{hash, link_folder, read_tree, write};
use support::make_test_app::TestFolder;

use super::restore::{back_up, make_app_with_backup, restore};

/// Changes the manifest of a backup.
pub fn edit(folder: &Path, change: impl FnOnce(&mut Value)) {
    let file = folder.join("manifest.json");
    let mut manifest = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    change(&mut manifest);
    std::fs::write(file, manifest.to_string()).unwrap();
}

/// Changes the database of a backup, and makes its hash fit again.
pub fn edit_database(folder: &Path, change: impl FnOnce(&Path)) {
    let file = folder.join("app.db");
    change(&file);
    let sha256 = hash(&std::fs::read(file).unwrap());
    edit(folder, |manifest| {
        manifest["database_sha256"] = json!(sha256)
    });
}

/// The file has a trigger, and the log beside it says that it was dropped. Only the file is in the manifest.
fn hide_trigger_in_log(file: &Path) {
    let log = file.with_extension("db-wal");
    let raw = Connection::open(file).unwrap();
    raw.execute_batch(&format!(
        "PRAGMA journal_mode = WAL; {TRIGGER}; PRAGMA wal_checkpoint(TRUNCATE); DROP TRIGGER t;"
    ))
    .unwrap();
    let both = [file, &log].map(|it| std::fs::read(it).unwrap());
    drop(raw);
    write(file, &both[0]);
    write(&log, &both[1]);
}

const TRIGGER: &str = "CREATE TRIGGER t AFTER INSERT ON setting BEGIN DELETE FROM activity; END";

fn run_sql(file: &Path, sql: &str) {
    Connection::open(file).unwrap().execute_batch(sql).unwrap();
}

#[tokio::test]
async fn a_backup_that_is_damaged_foreign_or_newer_is_refused_before_anything_changes() {
    let (app, folder) = make_app_with_backup().await;
    let outside = TestFolder::new();
    type Damage<'a> = (&'a str, Box<dyn Fn(&Path) + 'a>, &'a str);
    let name_file = |owner_id: &'static str, sha256: &'static str| {
        move |folder: &Path| {
            edit(folder, |manifest| {
                manifest["files"] = json!([{ "owner_id": owner_id, "sha256": sha256 }])
            })
        }
    };
    let owner = "7e0c7f3a-1111-4222-8333-444455556666";
    let sha = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let mut damages: Vec<Damage> = vec![
        (
            "no manifest",
            Box::new(|it| std::fs::remove_file(it.join("manifest.json")).unwrap()),
            "no backup",
        ),
        (
            "no JSON",
            Box::new(|it| write(&it.join("manifest.json"), b"{")),
            "damaged",
        ),
        (
            "other JSON",
            Box::new(|it| write(&it.join("manifest.json"), b"[1]")),
            "damaged",
        ),
        (
            "no database",
            Box::new(|it| std::fs::remove_file(it.join("app.db")).unwrap()),
            "damaged",
        ),
        (
            "changed database",
            Box::new(|it| run_sql(&it.join("app.db"), "UPDATE owner SET label = 'x'")),
            "damaged",
        ),
        (
            "broken database with the right hash",
            Box::new(|it| edit_database(it, |file| std::fs::write(file, [7; 8192]).unwrap())),
            "damaged",
        ),
        (
            "another number inside",
            Box::new(|it| edit_database(it, |file| run_sql(file, "PRAGMA user_version = 99"))),
            "damaged",
        ),
        (
            "a trigger that nobody knows",
            Box::new(|it| edit_database(it, |file| run_sql(file, TRIGGER))),
            "damaged",
        ),
        (
            "a trigger that a log beside the database hides",
            Box::new(|it| edit_database(it, hide_trigger_in_log)),
            "damaged",
        ),
        (
            "a view that nobody knows",
            Box::new(|it| {
                edit_database(it, |file| {
                    run_sql(file, "CREATE VIEW v AS SELECT * FROM owner")
                })
            }),
            "damaged",
        ),
        (
            "a table with a path as its name",
            Box::new(|it| {
                let sql = "CREATE TABLE \"..\\..\\made up\" (owner_id TEXT)";
                edit_database(it, |file| run_sql(file, sql))
            }),
            "damaged",
        ),
        (
            "a table with another rule",
            Box::new(|it| {
                let sql = "DROP TABLE stored_file;
                    CREATE TABLE stored_file (owner_id TEXT, sha256 TEXT, original_name TEXT)";
                edit_database(it, |file| run_sql(file, sql))
            }),
            "damaged",
        ),
        (
            "a table that is gone",
            Box::new(|it| edit_database(it, |file| run_sql(file, "DROP TABLE activity"))),
            "damaged",
        ),
        (
            "newer data",
            Box::new(|it| edit(it, |m| m["schema_version"] = json!(99))),
            "newer version",
        ),
        (
            "newer format",
            Box::new(|it| edit(it, |m| m["format_version"] = json!(2))),
            "newer version",
        ),
        (
            "no number",
            Box::new(|it| edit(it, |m| m["schema_version"] = json!(0))),
            "damaged",
        ),
        (
            "changed file",
            Box::new(|it| {
                let files = it.parent().unwrap().join("files");
                let place = read_tree(&files).into_keys().next().unwrap();
                std::fs::write(files.join(place), b"other").unwrap();
            }),
            "damaged",
        ),
        (
            "no files beside it",
            Box::new(|it| std::fs::remove_dir_all(it.parent().unwrap().join("files")).unwrap()),
            "damaged",
        ),
        (
            "files behind a link",
            Box::new(|it| {
                let files = it.parent().unwrap().join("files");
                std::fs::rename(&files, outside.path().join("files")).unwrap();
                link_folder(&files, &outside.path().join("files"));
            }),
            "is a link",
        ),
    ];
    for bad_owner in [
        "..",
        "..\\..",
        "C:",
        "C:\\Windows",
        "\\\\server\\share",
        "/",
        "CON",
        "NUL.txt",
        "",
        ".",
    ] {
        damages.push((
            "name of an owner",
            Box::new(name_file(bad_owner, sha)),
            "damaged",
        ));
    }
    for bad_hash in [
        "..",
        "../../../../a",
        "C:\\Windows\\win.ini",
        "aux",
        "",
        "é",
    ] {
        damages.push((
            "name of a file",
            Box::new(name_file(owner, bad_hash)),
            "damaged",
        ));
    }

    let before = read_tree(app.home());
    for (name, damage, words) in damages {
        let copy = TestFolder::new();
        for (path, bytes) in read_tree(folder.parent().unwrap()) {
            write(&copy.path().join(path), &bytes);
        }
        let backup = copy.path().join(folder.file_name().unwrap());
        damage(&backup);
        let damaged = read_tree(copy.path());
        let answer = restore(&app, &backup).await;
        assert_eq!(read_tree(copy.path()), damaged, "{name}");
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{name}");
        let problem = answer.problem();
        assert!(problem.contains(words), "{name}: {problem}");
        assert!(
            problem.starts_with("Nothing was restored"),
            "{name}: {problem}"
        );
    }
    for path in [
        "\\\\server\\share\\2026-10-06T12-00-00Z",
        "backups",
        "",
        "C:\\not there at all",
    ] {
        let answer = restore(&app, Path::new(path)).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{path}");
    }
    assert_eq!(read_tree(app.home()), before);
    assert_eq!(app.asked.list(), [""; 0]);
    assert_eq!(restore(&app, &folder).await.status, StatusCode::OK); // the undamaged one
}

#[tokio::test]
async fn a_backup_in_which_sqlite_keeps_statistics_is_restored() {
    let (app, _) = make_app_with_backup().await;
    app.open_raw().execute_batch("ANALYZE").unwrap();
    let folder = back_up(&app).await;
    assert_eq!(restore(&app, &folder).await.status, StatusCode::OK);
}
