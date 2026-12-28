use jiff::Timestamp;
use rules::ids::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::errors::{AppError, ErrorCode, Result};
use super::owner_db::{Json, OwnerDb, make_id};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    App,
    User,
}

pub struct Activity<'a> {
    pub actor: Actor,
    pub area: &'a str,
    pub kind: &'a str,
    pub summary: String,
    pub reason: String,
    /// What the undo of this kind needs. `None` means that it cannot be undone, and the summary says so.
    pub undo: Option<Value>,
}

/// In the same transaction as the change itself.
pub fn record_activity(db: &OwnerDb, activity: Activity, now: Timestamp) -> Result<Id> {
    let id = make_id();
    db.run(
        "INSERT INTO activity (owner_id, id, at, actor, area, kind, summary, reason, undo)
         VALUES (:owner_id, :id, :at, :actor, :area, :kind, :summary, :reason, :undo)",
        json!({
            "id": id,
            "at": now,
            "actor": activity.actor,
            "area": activity.area,
            "kind": activity.kind,
            "summary": activity.summary,
            "reason": activity.reason,
            "undo": activity.undo.map(Json),
        }),
    )?;
    Ok(id)
}

#[derive(Deserialize)]
struct Entry {
    area: String,
    kind: String,
    summary: String,
    undo: Option<Json<Value>>,
    undone_at: Option<Timestamp>,
}

/// Runs what the area registered for this kind. That answers `Conflict` if the thing was changed again since.
pub fn undo_activity(db: &OwnerDb, id: &Id, now: Timestamp) -> Result<()> {
    db.transaction(|| {
        let sql = "SELECT area, kind, summary, undo, undone_at FROM activity
            WHERE owner_id = :owner_id AND id = :id";
        let refuse = |code, message| Err(AppError::new(code, message));
        let Some(entry) = db.get::<Entry>(sql, json!({ "id": id }))? else {
            return refuse(ErrorCode::NotFound, "This entry doesn't exist any more.");
        };
        if entry.undone_at.is_some() {
            return refuse(ErrorCode::Conflict, "This was already undone.");
        }
        let Some(Json(data)) = entry.undo else {
            return refuse(ErrorCode::Conflict, "This can't be undone.");
        };
        db.services()
            .registry
            .run_undo(&entry.kind, db, data, now)?;
        let sql = "UPDATE activity SET undone_at = :now WHERE owner_id = :owner_id AND id = :id";
        db.run(sql, json!({ "id": id, "now": now }))?;
        let undone = Activity {
            actor: Actor::User,
            area: &entry.area,
            kind: "undo",
            summary: format!("Undid: {}. This can't be undone.", entry.summary),
            reason: "You asked for it".to_owned(),
            undo: None,
        };
        record_activity(db, undone, now).map(drop)
    })
}
