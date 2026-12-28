use engine::app::Parts;
use engine::core::activity::{Activity, Actor, record_activity, undo_activity};
use engine::core::errors::{AppError, ErrorCode, Result};
use engine::core::owner_db::OwnerDb;
use engine::core::settings::{SYNC_MINUTES, read_setting, save_setting};
use jiff::Timestamp;
use rules::ids::Id;
use serde::Deserialize;
use serde_json::{Value, json};
use support::make_test_app::{RunningApp, TestApp, make_test_app_with};

const CHANGED_AT: &str = "2026-10-06T12:00:00Z";
const UNDONE_AT: &str = "2026-10-06T12:05:00Z";

/// Stands for any change of any area.
#[derive(Deserialize)]
struct MinutesChanged {
    from: u32,
    to: u32,
}

fn register_undos(parts: &mut Parts) {
    let registry = &mut parts.registry;
    registry.register_undo("replaced", |_, _: Value, _| panic!("never called"));
    registry.register_undo("replaced", |_, _: Value, _| Ok(()));
    registry.register_undo("minutes_changed", |db, data: MinutesChanged, _| {
        if read_setting(db, &SYNC_MINUTES)? != data.to {
            return Err(AppError::new(
                ErrorCode::Conflict,
                "This was changed again since.",
            ));
        }
        save_setting(db, &SYNC_MINUTES, &data.from)
    });
    registry.register_undo("fails_at_the_end", |db, _: Value, _| {
        save_setting(db, &SYNC_MINUTES, &600)?;
        Err(AppError::internal("made up"))
    });
}

async fn make_app() -> RunningApp {
    let wanted = TestApp {
        now: CHANGED_AT,
        owners: &["ana", "ben"],
    };
    make_test_app_with(wanted, register_undos).await
}

fn record(db: &OwnerDb, kind: &str, undo: Option<Value>) -> Result<Id> {
    let activity = Activity {
        actor: Actor::User,
        area: "settings",
        kind,
        summary: "Asks Canvas every 30 minutes".into(),
        reason: "You changed it".into(),
        undo,
    };
    record_activity(db, activity, CHANGED_AT.parse().unwrap())
}

fn change_minutes(db: &OwnerDb, to: u32) -> Result<Id> {
    db.transaction(|| {
        let from = read_setting(db, &SYNC_MINUTES)?;
        save_setting(db, &SYNC_MINUTES, &to)?;
        record(
            db,
            "minutes_changed",
            Some(json!({ "from": from, "to": to })),
        )
    })
}

async fn undo(app: &RunningApp, owner: &str, id: &Id) -> Result<()> {
    let (id, now) = (id.clone(), UNDONE_AT.parse::<Timestamp>().unwrap());
    app.try_db(owner, move |db| undo_activity(db, &id, now))
        .await
}

async fn read_minutes(app: &RunningApp) -> u32 {
    app.db("ana", |db| read_setting(db, &SYNC_MINUTES)).await
}

#[derive(Debug, PartialEq, Deserialize)]
struct Row {
    at: String,
    actor: String,
    area: String,
    kind: String,
    summary: String,
    reason: String,
    can_undo: bool,
    undone_at: Option<String>,
}

async fn list_rows(app: &RunningApp) -> Vec<Row> {
    let sql = "SELECT *, undo IS NOT NULL AS can_undo FROM activity WHERE owner_id = :owner_id ORDER BY rowid";
    app.db("ana", move |db| db.all(sql, json!({}))).await
}

#[tokio::test]
async fn an_undo_puts_the_old_value_back_and_is_an_entry_of_its_own() {
    let app = make_app().await;
    let id = app.db("ana", |db| change_minutes(db, 30)).await;
    assert_eq!(read_minutes(&app).await, 30);

    undo(&app, "ana", &id).await.unwrap();

    assert_eq!(read_minutes(&app).await, 60);
    let changed = Row {
        at: CHANGED_AT.into(),
        actor: "user".into(),
        area: "settings".into(),
        kind: "minutes_changed".into(),
        summary: "Asks Canvas every 30 minutes".into(),
        reason: "You changed it".into(),
        can_undo: true,
        undone_at: Some(UNDONE_AT.into()),
    };
    let undone = Row {
        at: UNDONE_AT.into(),
        actor: "user".into(),
        area: "settings".into(),
        kind: "undo".into(),
        summary: "Undid: Asks Canvas every 30 minutes. This can't be undone.".into(),
        reason: "You asked for it".into(),
        can_undo: false,
        undone_at: None,
    };
    assert_eq!(list_rows(&app).await, [changed, undone]);
}

#[tokio::test]
async fn the_same_entry_can_not_be_undone_twice() {
    let app = make_app().await;
    let id = app.db("ana", |db| change_minutes(db, 30)).await;
    undo(&app, "ana", &id).await.unwrap();
    // Back at the value that the entry describes, so only the mark can stop a second undo.
    app.db("ana", |db| change_minutes(db, 30)).await;

    let error = undo(&app, "ana", &id).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(read_minutes(&app).await, 30);
    assert_eq!(list_rows(&app).await.len(), 3);
}

#[tokio::test]
async fn an_undo_after_a_later_change_is_a_conflict_and_changes_nothing() {
    let app = make_app().await;
    let id = app.db("ana", |db| change_minutes(db, 30)).await;
    app.db("ana", |db| change_minutes(db, 45)).await;

    let error = undo(&app, "ana", &id).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(read_minutes(&app).await, 45);
    let rows = list_rows(&app).await;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.undone_at.is_none()));
}

#[tokio::test]
async fn an_undo_that_fails_halfway_leaves_nothing_behind() {
    let app = make_app().await;
    let id = app
        .db("ana", |db| record(db, "fails_at_the_end", Some(json!({}))))
        .await;
    assert!(undo(&app, "ana", &id).await.is_err());
    assert_eq!(read_minutes(&app).await, 60);
    assert_eq!(list_rows(&app).await[0].undone_at, None);
}

#[tokio::test]
async fn what_can_not_be_undone_is_refused_with_words() {
    let app = make_app().await;
    let final_entry = app
        .db("ana", |db| record(db, "minutes_changed", None))
        .await;
    let error = undo(&app, "ana", &final_entry).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(error.message, "This can't be undone.");

    let of_ana = app.db("ana", |db| change_minutes(db, 30)).await;
    for (owner, id) in [("ben", &of_ana), ("ana", &Id::new("no-such-entry"))] {
        let error = undo(&app, owner, id).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
    }
    assert_eq!(read_minutes(&app).await, 30);
}

#[tokio::test]
async fn an_entry_that_no_area_can_undo_any_more_is_an_error_for_the_log() {
    let app = make_app().await;
    let unknown = app
        .db("ana", |db| record(db, "nobody_knows_this", Some(json!({}))))
        .await;
    let error = undo(&app, "ana", &unknown).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Internal);
    assert!(error.describe_cause().contains("nobody_knows_this"));

    let old = json!({ "from": "private words", "to": 30 });
    let old = app
        .db("ana", |db| record(db, "minutes_changed", Some(old)))
        .await;
    let error = undo(&app, "ana", &old).await.unwrap_err();
    assert!(error.describe_cause().contains("minutes_changed"));
    assert!(!format!("{error:?}").contains("private"), "{error:?}");
}

#[tokio::test]
async fn the_same_name_again_replaces_what_was_registered() {
    let app = make_app().await;
    let id = app
        .db("ana", |db| record(db, "replaced", Some(json!({}))))
        .await;
    undo(&app, "ana", &id).await.unwrap();
}
