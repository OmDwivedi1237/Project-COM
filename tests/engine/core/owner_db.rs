use engine::core::errors::{AppError, ErrorCode, Result};
use engine::core::owner_db::{Json, OwnerDb};
use jiff::Timestamp;
use jiff::civil::Date;
use rules::ids::Id;
use rusqlite::Error::{InvalidParameterName, MultipleStatement};
use serde::{Deserialize, Serialize};
use serde_json::json;
use support::make_test_app::{RunningApp, TestApp, make_test_app};

const ADD: &str = "INSERT INTO setting (owner_id, key, value) VALUES (:owner_id, :key, :value)";
const COUNT: &str = "SELECT count(*) FROM setting WHERE owner_id = :owner_id";

async fn make_app() -> RunningApp {
    make_test_app(TestApp {
        now: "2026-10-06T12:00:00Z",
        owners: &["ana", "ben"],
    })
    .await
}

fn add(db: &OwnerDb, key: &str) -> Result<usize> {
    db.run(ADD, json!({ "key": key, "value": "1" }))
}

async fn count(app: &RunningApp, owner: &str) -> u32 {
    app.db(owner, |db| db.get(COUNT, json!({}))).await.unwrap()
}

fn find_sql_error(error: &AppError) -> &rusqlite::Error {
    let source = error.source.as_ref().expect("a cause");
    source.downcast_ref().expect("an error of the database")
}

#[tokio::test]
async fn sql_that_forgets_the_owner_fails() {
    let app = make_app().await;
    app.db("ana", |db| add(db, "a")).await;

    for sql in [
        "DELETE FROM setting",
        "DELETE FROM setting -- WHERE owner_id = :owner_id",
    ] {
        let error = app.try_db("ben", |db| db.run(sql, json!({}))).await;
        let error = error.unwrap_err();
        assert_eq!(error.code, ErrorCode::Internal);
        let name =
            matches!(find_sql_error(&error), InvalidParameterName(name) if name == ":owner_id");
        assert!(name, "{error:?}");
    }
    let sql = "SELECT key FROM setting";
    assert!(
        app.try_db("ben", |db| db.all::<String>(sql, json!({})))
            .await
            .is_err()
    );
    assert!(
        app.try_db("ben", |db| db.get::<String>(sql, json!({})))
            .await
            .is_err()
    );
    assert_eq!(count(&app, "ana").await, 1);
}

#[tokio::test]
async fn one_owner_never_sees_or_changes_the_rows_of_another() {
    let app = make_app().await;
    app.db("ana", |db| add(db, "same")).await;
    app.db("ben", |db| add(db, "same")).await;

    let sql = "DELETE FROM setting WHERE owner_id = :owner_id";
    assert_eq!(app.db("ben", |db| db.run(sql, json!({}))).await, 1);
    assert_eq!(count(&app, "ben").await, 0);
    assert_eq!(count(&app, "ana").await, 1);
}

#[tokio::test]
async fn a_caller_can_not_name_the_owner_itself() {
    let app = make_app().await;
    let ana = app.owner("ana").clone();
    let result = app
        .try_db("ben", move |db| {
            db.get::<u32>(COUNT, json!({ "owner_id": ana }))
        })
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn parameters_and_values_have_to_fit_exactly() {
    let app = make_app().await;
    for (problem, params) in [
        ("a parameter without a value", json!({ "key": "a" })),
        (
            "a value without a parameter",
            json!({ "key": "a", "value": "1", "extra": 1 }),
        ),
        (
            "a list that is no Json<T>",
            json!({ "key": "a", "value": [1] }),
        ),
        (
            "a number that doesn't fit",
            json!({ "key": "a", "value": u64::MAX }),
        ),
        ("no names", json!(["a", "1"])),
    ] {
        let result = app.try_db("ana", |db| db.run(ADD, params)).await;
        assert!(result.is_err(), "{problem}");
    }
    // SQLite itself would take NULL for each of these.
    for forgotten in [":key", "?", "?7", "@owner_id"] {
        let sql = format!("SELECT 1 FROM owner WHERE id = :owner_id AND {forgotten} IS NULL");
        let read = app.try_db("ana", move |db| db.get::<u32>(&sql, json!({})));
        assert!(read.await.is_err(), "{forgotten}");
    }
    assert_eq!(count(&app, "ana").await, 0);
}

#[tokio::test]
async fn a_second_statement_is_never_dropped_in_silence() {
    let app = make_app().await;
    let sql = "SELECT :owner_id; DELETE FROM setting";
    let error = app
        .try_db("ana", |db| db.all::<String>(sql, json!({})))
        .await;
    assert!(matches!(
        find_sql_error(&error.unwrap_err()),
        MultipleStatement
    ));
}

#[tokio::test]
async fn a_child_can_not_point_at_the_parent_of_another_owner() {
    let app = make_app().await;
    app.open_raw()
        .execute_batch(
            "CREATE TABLE parent (
               owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL,
               PRIMARY KEY (owner_id, id)) STRICT;
             CREATE TABLE child (
               owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL, parent_id TEXT NOT NULL,
               PRIMARY KEY (owner_id, id),
               FOREIGN KEY (owner_id, parent_id) REFERENCES parent(owner_id, id)) STRICT;",
        )
        .unwrap();
    let parent = "INSERT INTO parent (owner_id, id) VALUES (:owner_id, 'p')";
    app.db("ana", move |db| db.run(parent, json!({}))).await;

    let child = "INSERT INTO child (owner_id, id, parent_id) VALUES (:owner_id, 'c', 'p')";
    assert!(
        app.try_db("ben", move |db| db.run(child, json!({})))
            .await
            .is_err()
    );
    assert_eq!(app.db("ana", move |db| db.run(child, json!({}))).await, 1);
}

#[tokio::test]
async fn a_transaction_keeps_everything_or_nothing() {
    let app = make_app().await;
    let failed = app
        .try_db("ana", |db| {
            db.transaction(|| {
                add(db, "a")?;
                add(db, "a") // the key is taken
            })
        })
        .await;
    assert!(failed.is_err());
    assert_eq!(count(&app, "ana").await, 0);

    let work = |db: &OwnerDb| {
        db.transaction(|| {
            add(db, "a")?;
            db.transaction(|| add(db, "b"))?;
            add(db, "c")
        })
    };
    app.db("ana", work).await;
    assert_eq!(count(&app, "ana").await, 3);
}

#[tokio::test]
async fn an_inner_transaction_that_failed_rolls_back_the_outer_one_that_goes_on() {
    let app = make_app().await;
    let result = app
        .try_db("ana", |db| {
            db.transaction(|| {
                add(db, "outer")?;
                let inner: Result<()> = db.transaction(|| {
                    add(db, "inner")?;
                    Err(AppError::new(ErrorCode::Conflict, "Made up."))
                });
                assert!(inner.is_err());
                add(db, "after")
            })
        })
        .await;
    assert!(result.is_err());
    assert_eq!(count(&app, "ana").await, 0);

    // The next transaction doesn't remember it.
    app.db("ana", |db| db.transaction(|| add(db, "next"))).await;
    assert_eq!(count(&app, "ana").await, 1);
}

#[tokio::test]
async fn nothing_is_kept_after_sqlite_ended_the_transaction_by_itself() {
    let app = make_app().await;
    let result = app
        .try_db("ana", |db| {
            db.transaction(|| {
                add(db, "a")?;
                // Stands for a full disk: the error also ends the transaction.
                let sql = "INSERT OR ROLLBACK INTO setting (owner_id, key, value) VALUES (:owner_id, 'a', '1')";
                assert!(db.run(sql, json!({})).is_err());
                assert!(add(db, "ignored").is_err());
                let inner = db.transaction(|| add(db, "ignored too"));
                assert!(inner.is_err());
                Ok(())
            })
        })
        .await;
    assert!(result.is_err());
    assert_eq!(count(&app, "ana").await, 0);

    app.db("ana", |db| db.transaction(|| add(db, "next"))).await;
    assert_eq!(count(&app, "ana").await, 1);
}

#[tokio::test]
async fn a_panic_inside_a_transaction_is_rolled_back_and_the_next_call_works() {
    let app = make_app().await;
    let (engine, ana) = (app.engine.clone(), app.owner("ana").clone());
    let call = tokio::spawn(async move {
        let work = |db: &OwnerDb| {
            db.transaction(|| {
                add(db, "a")?;
                if true {
                    panic!("on purpose");
                }
                Ok(())
            })
        };
        engine.with_db(&ana, work).await
    });
    assert!(call.await.unwrap_err().is_panic());

    assert_eq!(count(&app, "ana").await, 0);
    app.db("ana", |db| db.transaction(|| add(db, "b"))).await;
    assert_eq!(count(&app, "ana").await, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn fifty_calls_at_once_lose_nothing() {
    let app = make_app().await;
    app.db("ana", |db| {
        db.run(ADD, json!({ "key": "sum", "value": "0" }))
    })
    .await;
    let calls: Vec<_> = (0..50)
        .map(|_| {
            let (engine, ana) = (app.engine.clone(), app.owner("ana").clone());
            let work = |db: &OwnerDb| {
                db.transaction(|| {
                    let read =
                        "SELECT CAST(value AS INTEGER) FROM setting WHERE owner_id = :owner_id";
                    let sum: u32 = db.get(read, json!({}))?.unwrap();
                    let write = "UPDATE setting SET value = :value WHERE owner_id = :owner_id";
                    db.run(write, json!({ "value": (sum + 1).to_string() }))
                })
            };
            tokio::spawn(async move { engine.with_db(&ana, work).await })
        })
        .collect();
    for call in calls {
        call.await.unwrap().unwrap();
    }
    let sql = "SELECT value FROM setting WHERE owner_id = :owner_id";
    let sum: Option<String> = app.db("ana", |db| db.get(sql, json!({}))).await;
    assert_eq!(sum.unwrap(), "50");
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Color {
    DarkBlue,
}

/// One of each kind of column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Sample {
    id: Id,
    color: Color,
    is_followed: bool,
    is_hidden: bool,
    size_bytes: i64,
    ratio: f64,
    room: Option<String>,
    note: Option<String>,
    starts_on: Date,
    due_at: Timestamp,
    seen_at: Option<Timestamp>,
    payload: Json<Vec<Option<String>>>,
}

fn make_sample() -> Sample {
    Sample {
        id: Id::new("s"),
        color: Color::DarkBlue,
        is_followed: true,
        is_hidden: false,
        size_bytes: 5_000_000_000,
        ratio: 0.5,
        room: Some("Übung \"3\"".into()),
        note: None,
        starts_on: "2026-10-06".parse().unwrap(),
        due_at: "2026-10-06T03:59:00Z".parse().unwrap(),
        seen_at: None,
        payload: Json(vec![Some("a \"b\"".into()), None]),
    }
}

fn make_sample_table(app: &RunningApp) {
    let sql = "CREATE TABLE sample (
        owner_id TEXT NOT NULL, id TEXT NOT NULL, color TEXT NOT NULL, is_followed INTEGER NOT NULL,
        is_hidden INTEGER NOT NULL, size_bytes INTEGER NOT NULL, ratio REAL NOT NULL, room TEXT, note TEXT,
        starts_on TEXT NOT NULL, due_at TEXT NOT NULL, seen_at TEXT, payload TEXT NOT NULL) STRICT";
    app.open_raw().execute_batch(sql).unwrap();
}

const ADD_SAMPLE: &str =
    "INSERT INTO sample VALUES (:owner_id, :id, :color, :is_followed, :is_hidden,
    :size_bytes, :ratio, :room, :note, :starts_on, :due_at, :seen_at, :payload)";
const READ_SAMPLE: &str = "SELECT * FROM sample WHERE owner_id = :owner_id";

#[tokio::test]
async fn a_struct_is_written_and_read_back_unchanged() {
    let app = make_app().await;
    make_sample_table(&app);
    app.db("ana", |db| db.run(ADD_SAMPLE, json!(make_sample())))
        .await;

    let read = app.db("ana", |db| db.get(READ_SAMPLE, json!({}))).await;
    assert_eq!(read, Some(make_sample()));
    let none: Option<Sample> = app.db("ben", |db| db.get(READ_SAMPLE, json!({}))).await;
    assert_eq!(none, None);

    let text = |column: &str| -> String {
        let sql = format!("SELECT {column} FROM sample");
        app.open_raw()
            .query_row(&sql, [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(text("due_at"), "2026-10-06T03:59:00Z");
    assert_eq!(text("starts_on"), "2026-10-06");
    assert_eq!(text("color"), "dark_blue");
    assert_eq!(text("payload"), r#"["a \"b\"",null]"#);
}

#[tokio::test]
async fn get_gives_the_first_row_in_the_order_of_the_sql() {
    let app = make_app().await;
    app.db("ana", |db| {
        add(db, "a")?;
        add(db, "b")
    })
    .await;
    let sql = "SELECT key FROM setting WHERE owner_id = :owner_id ORDER BY key";
    let first: Option<String> = app.db("ana", |db| db.get(sql, json!({}))).await;
    assert_eq!(first.as_deref(), Some("a"));
}

#[tokio::test]
async fn an_error_about_a_row_names_the_column_and_never_its_content() {
    let app = make_app().await;
    make_sample_table(&app);
    app.db("ana", |db| db.run(ADD_SAMPLE, json!(make_sample())))
        .await;
    for (column, content) in [
        ("due_at", "private words"),
        ("color", "private words"),
        ("payload", "\"private words\""),
    ] {
        app.open_raw()
            .execute(&format!("UPDATE sample SET {column} = ?1"), [content])
            .unwrap();
        let read = app.try_db("ana", |db| db.get::<Sample>(READ_SAMPLE, json!({})));
        let error = read.await.unwrap_err();
        let cause = error.describe_cause();
        assert!(cause.contains(column), "{cause}");
        assert!(!format!("{error:?}{cause}").contains("private"), "{cause}");
        let good = json!(make_sample())[column].as_str().unwrap().to_owned();
        app.open_raw()
            .execute(&format!("UPDATE sample SET {column} = ?1"), [good])
            .unwrap();
    }
}

#[tokio::test]
async fn an_area_reaches_the_platform_through_the_database() {
    let app = make_app().await;
    app.db("ana", |db| {
        (db.services().platform.open_url)("https://example.com/")
    })
    .await;
    assert_eq!(app.asked.list(), ["open_url https://example.com/"]);
}
