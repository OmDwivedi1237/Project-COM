//! The routes of the core itself: who asks, how the app is, settings, and opening things on the PC.
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::access_guard::PhoneLogin;
use super::autostart::{AutostartSwitch, PcSettings};
use super::caller::Caller;
use super::errors::{AppError, ErrorCode, Result};
use super::http::{Input, pc_only};
use super::jobs::{JobProblem, list_job_problems, read_last_run};
use super::owner_db::OwnerDb;
use super::phone_listener::PhoneState;
use crate::app::Engine;
use crate::backup::job::{BackupAge, BackupSettings, read_backup_ages};

/// Windows' command line, where the address ends up, has a limit too.
const LONGEST_URL_BYTES: usize = 2000;

pub fn routes() -> Router<Engine> {
    Router::new()
        .route("/api/me", get(read_me))
        .route("/api/health", get(read_health))
        .route("/api/settings", get(read_settings))
        .route(
            "/api/settings/phone",
            post(switch_phone_access).layer(pc_only()),
        )
        .route(
            "/api/settings/phone/allow",
            post(allow_phone).layer(pc_only()),
        )
        .route(
            "/api/settings/phone/refuse",
            post(refuse_phone).layer(pc_only()),
        )
        .route(
            "/api/settings/autostart",
            post(switch_autostart).layer(pc_only()),
        )
        .route("/api/open", post(open_target).layer(pc_only()))
}

#[derive(Serialize, TS)]
#[ts(export)]
struct Me {
    caller: Caller,
}

/// So that a screen leaves out what only works in the window.
async fn read_me(caller: Caller) -> Json<Me> {
    Json(Me { caller })
}

#[derive(Serialize, TS)]
#[ts(export)]
struct Health {
    version: &'static str,
    last_job_at: Option<Timestamp>,
    job_problems: Vec<JobProblem>,
    /// Why the phone can't reach the app although phone access is on.
    phone_problem: Option<String>,
    /// What this start could not do, for example a restore.
    start_problem: Option<String>,
    /// The app's own folder first, then the second one if there is one.
    backups: Vec<BackupAge>,
}

async fn read_health(State(engine): State<Engine>, caller: Caller) -> Result<Json<Health>> {
    let now = engine.now();
    let read = move |db: &OwnerDb| {
        Ok((
            read_last_run(db)?,
            list_job_problems(db)?,
            read_backup_ages(db, now)?,
        ))
    };
    let (last_job_at, mut job_problems, backups) =
        engine.with_db(&engine.owner_of(&caller), read).await?;
    let mut start_problem = engine.start_news.problem.clone();
    // The words can hold paths, and with them the name of the student on this PC.
    if caller == Caller::Phone {
        for problem in &mut job_problems {
            problem.message = engine.jobs.explain_for_phone(problem);
        }
        start_problem = start_problem
            .map(|_| "The last start of the app had a problem. Look at it on your PC.".to_owned());
    }
    Ok(Json(Health {
        version: env!("CARGO_PKG_VERSION"),
        last_job_at,
        job_problems,
        phone_problem: engine.phone.problem(),
        start_problem,
        backups,
    }))
}

#[derive(Serialize, TS)]
#[ts(export)]
struct Settings {
    /// Only for the window, as the two below: paths and logins are not for the phone.
    pc: Option<PcSettings>,
    phone: Option<PhoneState>,
    backup: Option<BackupSettings>,
}

async fn read_settings(State(engine): State<Engine>, caller: Caller) -> Result<Json<Settings>> {
    let (pc, phone, backup) = match caller {
        Caller::Window => (
            Some(engine.read_pc_settings()),
            Some(engine.read_phone_state().await?),
            Some(
                engine
                    .read_backup_settings(&engine.owner_of(&caller))
                    .await?,
            ),
        ),
        Caller::Phone => (None, None, None),
    };
    Ok(Json(Settings { pc, phone, backup }))
}

async fn switch_autostart(
    State(engine): State<Engine>,
    Input(switch): Input<AutostartSwitch>,
) -> Result<()> {
    engine.switch_autostart(switch.is_on).await
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct PhoneSwitch {
    is_on: bool,
}

async fn switch_phone_access(
    State(engine): State<Engine>,
    Input(switch): Input<PhoneSwitch>,
) -> Result<()> {
    engine.switch_phone_access(switch.is_on).await
}

async fn allow_phone(
    State(engine): State<Engine>,
    Input(visitor): Input<PhoneLogin>,
) -> Result<()> {
    engine.allow_phone(visitor).await
}

async fn refuse_phone(
    State(engine): State<Engine>,
    Input(visitor): Input<PhoneLogin>,
) -> Result<()> {
    engine.refuse_phone(visitor).await
}

/// `{ "url": "https://example.com/" }` or `{ "folder": "backups" }`.
#[derive(Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
enum OpenTarget {
    Url(String),
    Folder(OpenFolder),
}

/// By name, so that no path comes in from outside.
#[derive(Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
enum OpenFolder {
    Backups,
    Exports,
}

async fn open_target(State(engine): State<Engine>, Input(target): Input<OpenTarget>) -> Result<()> {
    // On a thread for things that take a moment. It holds no lock while Windows works.
    let open = move || {
        let platform = &engine.services.platform;
        match target {
            OpenTarget::Url(url) if url.len() > LONGEST_URL_BYTES => Err(AppError::new(
                ErrorCode::BadRequest,
                "This web address is too long for the app to open.",
            )),
            OpenTarget::Url(url) if is_safe_url(&url) => (platform.open_url)(&url),
            OpenTarget::Url(_) => Err(AppError::new(
                ErrorCode::BadRequest,
                "The app only opens web addresses that start with https://.",
            )),
            OpenTarget::Folder(folder) => {
                let folder = engine.home.join(match folder {
                    OpenFolder::Backups => "backups",
                    OpenFolder::Exports => "exports",
                });
                if !folder.is_dir() {
                    return Err(AppError::new(
                        ErrorCode::NotFound,
                        "This folder isn't there yet. The app makes it when it first needs it.",
                    ));
                }
                (platform.open_folder)(&folder)
            }
        }
    };
    tokio::task::spawn_blocking(open)
        .await
        .map_err(AppError::internal)?
}

/// Windows hands the address to the browser as part of a command line. So nothing gets through that could end the
/// quotes around it: a browser writes such signs as `%22` anyway.
fn is_safe_url(url: &str) -> bool {
    let is_plain = |sign: u8| sign.is_ascii_graphic() && !b"\"\\<>`".contains(&sign);
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // A name before an `@` only looks like the address.
    !host.is_empty() && !host.contains('@') && url.bytes().all(is_plain)
}
