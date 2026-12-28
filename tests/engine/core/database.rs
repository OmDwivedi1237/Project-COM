use std::path::Path;

use engine::app::{Engine, Parts};
use engine::core::caller::Caller;
use engine::core::database::{Database, MIGRATIONS};
use engine::core::errors::{AppError, ErrorCode, Result, explain_start_failure};
use jiff::Timestamp;
use rusqlite::Connection;
use serde_json::json;
use support::fakes::make_fake_platform;
use support::make_test_app::{ANY_PORT, TestApp, TestFolder, make_test_app};

const NEXT: &str = "CREATE TABLE extra (owner_id TEXT NOT NULL) STRICT;";

fn open_engine(home: &Path) -> Result<Engine> {
    Engine::open(
        home,
        Parts::new(Timestamp::now, make_fake_platform().0, ANY_PORT),
    )
}

fn no_copy(_: &Connection) -> Result<()> {
    Ok(())
}

fn read_version(file: &Path) -> u32 {
    let raw = Connection::open(file).unwrap();
    raw.query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

#[tokio::test]
async fn data_and_owner_are_still_there_after_the_app_was_closed_and_opened() {
    let folder = TestFolder::new();
    let first = open_engine(folder.path()).unwrap();
    let owner = first.owner_of(&Caller::Window);
    let sql = "INSERT INTO setting (owner_id, key, value) VALUES (:owner_id, 'made_up', '7')";
    first
        .with_db(&owner, move |db| db.run(sql, json!({})))
        .await
        .unwrap();
    drop(first);

    let second = open_engine(folder.path()).unwrap();
    assert_eq!(second.owner_of(&Caller::Phone), owner);
    let sql = "SELECT value FROM setting WHERE owner_id = :owner_id";
    let values = second.with_db(&owner, move |db| db.all::<String>(sql, json!({})));
    assert_eq!(values.await.unwrap(), ["7"]);
}

#[test]
fn a_migration_that_fails_changes_nothing() {
    let folder = TestFolder::new();
    let file = folder.path().join("app.db");
    let owner = Database::open(&file, &MIGRATIONS, no_copy)
        .and_then(|database| database.find_or_make_owner(Timestamp::now()))
        .unwrap();
    let version = read_version(&file);

    // Its first two statements work.
    let broken =
        format!("{NEXT} UPDATE owner SET label = 'changed'; INSERT INTO nowhere VALUES (1);");
    let with_broken = [&MIGRATIONS[..], &[&broken]].concat();
    assert!(Database::open(&file, &with_broken, no_copy).is_err());

    assert_eq!(read_version(&file), version);
    let raw = Connection::open(&file).unwrap();
    assert!(!raw.table_exists(None, "extra").unwrap());
    let label: String = raw
        .query_row("SELECT label FROM owner", [], |row| row.get(0))
        .unwrap();
    assert_eq!(label, "Me");

    let repaired = Database::open(&file, &[&MIGRATIONS[..], &[NEXT]].concat(), no_copy).unwrap();
    assert_eq!(read_version(&file), version + 1);
    let still = repaired.find_or_make_owner(Timestamp::now()).unwrap();
    assert_eq!(still, owner);
}

#[test]
fn data_is_copied_before_a_migration_and_stays_as_it_is_if_that_fails() {
    let folder = TestFolder::new();
    let file = folder.path().join("app.db");
    let never = |_: &Connection| -> Result<()> { panic!("there is nothing to copy") };
    drop(Database::open(&file, &MIGRATIONS, never).unwrap());
    drop(Database::open(&file, &MIGRATIONS, never).unwrap());
    let version = read_version(&file);

    let newer = [&MIGRATIONS[..], &[NEXT]].concat();
    let refuse = |_: &Connection| Err(AppError::new(ErrorCode::Internal, "Made up: it is full."));
    let error = Database::open(&file, &newer, refuse).err().unwrap();
    assert_eq!(error.message, "Made up: it is full.");
    assert_eq!(read_version(&file), version);

    let copy = |connection: &Connection| {
        assert!(!connection.table_exists(None, "extra")?);
        Ok(())
    };
    let mut was_copied = false;
    let copy = |connection: &Connection| {
        was_copied = true;
        copy(connection)
    };
    drop(Database::open(&file, &newer, copy).unwrap());
    assert!(was_copied);
    assert_eq!(read_version(&file), version + 1);
}

#[test]
fn data_from_a_newer_app_is_refused_with_words_and_left_alone() {
    let folder = TestFolder::new();
    let file = folder.path().join("app.db");
    let newer = [&MIGRATIONS[..], &[NEXT]].concat();
    drop(Database::open(&file, &newer, no_copy).unwrap());
    let before = std::fs::read(&file).unwrap();

    let refuse = || -> AppError { Database::open(&file, &MIGRATIONS, no_copy).err().unwrap() };
    let words = explain_start_failure(&refuse(), folder.path());
    assert!(words.contains("newer version"), "{words}");
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[tokio::test]
async fn the_database_is_open_with_a_write_ahead_log_and_waits_for_another_writer() {
    let app = make_test_app(TestApp::default()).await;
    let raw = app.open_raw();
    let mode: String = raw
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "wal");

    raw.execute_batch("BEGIN IMMEDIATE").unwrap();
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        raw.execute_batch("COMMIT").unwrap();
    });
    let sql = "INSERT INTO setting (owner_id, key, value) VALUES (:owner_id, 'made_up', '7')";
    assert_eq!(app.db("ana", move |db| db.run(sql, json!({}))).await, 1);
    release.join().unwrap();
}

/// Tables that hold a row without saying whose it is, or a link that could point at another owner's row.
fn find_tables_without_owner(raw: &Connection) -> Vec<String> {
    let list = |sql: &str, table: &str| -> Vec<String> {
        let mut statement = raw.prepare(sql).unwrap();
        let names = statement.query_map([table], |row| row.get(0)).unwrap();
        names.map(rusqlite::Result::unwrap).collect()
    };
    // SQLite makes the `shadow` tables for a search table, which has the column itself.
    let tables = list(
        "SELECT name FROM pragma_table_list
         WHERE schema = 'main' AND type <> 'shadow' AND name NOT LIKE 'sqlite_%' AND name <> ?1",
        "owner",
    );
    assert!(!tables.is_empty());
    let has_column = |table: &String| {
        let columns = list("SELECT name FROM pragma_table_xinfo(?1)", table);
        columns.iter().any(|name| name == "owner_id")
    };
    let links_without_owner = |table: &String| {
        // `to` is empty when the link names no columns, and then it means the key of the other table.
        list(
            "SELECT \"table\" FROM pragma_foreign_key_list(?1) GROUP BY id
             HAVING NOT max(\"from\" = 'owner_id' AND (\"to\" = 'owner_id' OR \"table\" = 'owner'))",
            table,
        )
    };
    tables
        .into_iter()
        .filter(|table| !has_column(table) || !links_without_owner(table).is_empty())
        .collect()
}

#[tokio::test]
async fn every_table_and_every_link_has_an_owner() {
    let app = make_test_app(TestApp::default()).await;
    assert_eq!(find_tables_without_owner(&app.open_raw()), [""; 0]);
}

#[test]
fn a_table_or_link_without_an_owner_is_found() {
    let raw = Connection::open_in_memory().unwrap();
    raw.execute_batch(
        "CREATE TABLE owner (id TEXT PRIMARY KEY);
         CREATE TABLE parent (owner_id TEXT REFERENCES owner(id), id TEXT UNIQUE, PRIMARY KEY (owner_id, id));
         CREATE TABLE child (owner_id TEXT REFERENCES owner(id), parent_id TEXT,
           FOREIGN KEY (owner_id, parent_id) REFERENCES parent(owner_id, id));
         CREATE VIRTUAL TABLE search USING fts5(owner_id UNINDEXED, body);
         CREATE TABLE no_owner (id TEXT);
         CREATE TABLE loose_link (owner_id TEXT REFERENCES owner(id), parent_id TEXT REFERENCES parent(id));
         CREATE VIRTUAL TABLE search_without_owner USING fts5(body);",
    )
    .unwrap();
    let mut found = find_tables_without_owner(&raw);
    found.sort();
    assert_eq!(found, ["loose_link", "no_owner", "search_without_owner"]);
}
