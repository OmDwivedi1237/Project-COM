//! Everything here is only for the window.
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::backup::{BACKUPS, SECOND_BACKUPS, read_manifest};
use super::export::Export;
use super::files::list_finished;
use crate::app::Engine;
use crate::core::caller::Caller;
use crate::core::errors::Result;
use crate::core::http::{Input, pc_only};
use crate::core::settings::{SECOND_BACKUP, read_setting};

pub fn routes() -> Router<Engine> {
    Router::new()
        .route("/api/backups", get(list_backups))
        .route("/api/backups/now", post(back_up_now))
        .route("/api/backups/second-folder", post(choose_second_folder))
        .route("/api/backups/restore", post(restore))
        .route("/api/export", post(export))
        .route("/api/delete-everything", post(delete_everything))
        .route_layer(pc_only())
}

async fn back_up_now(State(engine): State<Engine>, caller: Caller) -> Result<()> {
    engine.back_up_now(&engine.owner_of(&caller)).await
}

/// `null`: no second folder.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct SecondFolder {
    path: Option<String>,
}

async fn choose_second_folder(
    State(engine): State<Engine>,
    caller: Caller,
    Input(second): Input<SecondFolder>,
) -> Result<()> {
    engine
        .choose_second_folder(&engine.owner_of(&caller), second.path)
        .await
}

/// The folder of one backup, from the list or typed.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct RestoreFrom {
    path: String,
}

async fn restore(
    State(engine): State<Engine>,
    caller: Caller,
    Input(from): Input<RestoreFrom>,
) -> Result<()> {
    engine.restore(&engine.owner_of(&caller), from.path).await
}

async fn export(State(engine): State<Engine>, caller: Caller) -> Result<Json<Export>> {
    engine.export(&engine.owner_of(&caller)).await.map(Json)
}

/// The word is asked for here too, so that no slip of a screen deletes anything.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct DeleteEverything {
    word: String,
    with_backups: bool,
}

async fn delete_everything(
    State(engine): State<Engine>,
    caller: Caller,
    Input(what): Input<DeleteEverything>,
) -> Result<()> {
    engine
        .delete_everything(&engine.owner_of(&caller), &what.word, what.with_backups)
        .await
}

#[derive(Serialize, TS)]
#[ts(export)]
struct FoundBackup {
    path: String,
    made_at: Timestamp,
    app_version: String,
    is_second: bool,
}

/// What can be restored, the newest first. A folder that is gone or can't be read has none.
async fn list_backups(
    State(engine): State<Engine>,
    caller: Caller,
) -> Result<Json<Vec<FoundBackup>>> {
    let owner = engine.owner_of(&caller);
    let find = move || {
        let second = engine.with_db_here(&owner, |db| read_setting(db, &SECOND_BACKUP))?;
        let second = second.map(|second| (true, second.folder.join(SECOND_BACKUPS)));
        let roots = std::iter::once((false, engine.home.join(BACKUPS))).chain(second);
        let mut found = Vec::new();
        for (is_second, root) in roots {
            let folders = list_finished(&root).unwrap_or_else(|error| {
                tracing::warn!(
                    cause = error.describe_cause(),
                    "a folder of backups can't be read"
                );
                Vec::new()
            });
            found.extend(folders.into_iter().filter_map(|folder| {
                let manifest = read_manifest(&folder).ok()?;
                Some(FoundBackup {
                    path: folder.display().to_string(),
                    made_at: manifest.made_at,
                    app_version: manifest.app_version,
                    is_second,
                })
            }));
        }
        found.sort_by(|one, other| (other.made_at, &other.path).cmp(&(one.made_at, &one.path)));
        Ok(Json(found))
    };
    crate::core::database::run_blocking(find).await
}
