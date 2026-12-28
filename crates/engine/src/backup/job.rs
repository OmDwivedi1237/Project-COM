//! When backups are made, and what the student is told about them.
use std::sync::Arc;

use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use rules::ids::Id;
use serde::Serialize;
use ts_rs::TS;

use super::backup::{
    BACKUPS, MissingFiles, SECOND_BACKUPS, copy_backup, copy_into, delete_old_backups, explain,
    make_backup,
};
use super::export::copies_folder;
use super::pending::list_old_data;
use super::second_folder::{check_second_folder, read_path};
use crate::app::Engine;
use crate::core::database::run_blocking;
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::jobs::{Job, JobMoment, save_problem, save_start, save_success};
use crate::core::owner_db::OwnerDb;
use crate::core::secret_store::list_missing_secrets;
use crate::core::settings::{
    LAST_BACKUP_AT, RESTORED_AT, SECOND_BACKUP, SecondBackup, read_setting, save_setting,
};

const NAME: &str = "backup";
const DUE_AFTER: SignedDuration = SignedDuration::from_hours(24);
const PAUSE_AFTER_TRY: SignedDuration = SignedDuration::from_hours(1);
/// Then the student is told in bold words.
const LATE_AFTER: SignedDuration = SignedDuration::from_hours(48);

pub struct BackupJob;

#[async_trait]
impl Job for BackupJob {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        "The backup"
    }

    fn is_due(&self, db: &OwnerDb, at: JobMoment) -> Result<bool> {
        let last = read_setting(db, &LAST_BACKUP_AT)?;
        let second = read_setting(db, &SECOND_BACKUP)?;
        let is_behind = second.is_some_and(|second| second.last_good_at != last);
        Ok((is_older(last, at.now, DUE_AFTER) || is_behind)
            && is_older(at.last_started_at, at.now, PAUSE_AFTER_TRY))
    }

    async fn run(&self, engine: &Engine, owner: &Id, at: JobMoment) -> Result<()> {
        engine.back_up(owner, at.now, false).await
    }
}

/// One that never was is older too, and so is one that lies far in the future, because then the clock was wrong.
fn is_older(last: Option<Timestamp>, now: Timestamp, than: SignedDuration) -> bool {
    last.is_none_or(|last| now.duration_since(last).abs() > than)
}

impl Engine {
    /// Backup, restore, export, delete and saving a token run one after the other, on a thread that may take its time.
    /// None begins once the app is about to restart, because its result would be lost.
    pub(crate) async fn work_alone<T: Send + 'static>(
        &self,
        restarts: bool,
        work: impl FnOnce(&Engine) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let mut is_restarting = Arc::clone(&self.data_work).lock_owned().await;
        if *is_restarting {
            return Err(AppError::new(
                ErrorCode::Conflict,
                "The app is about to restart. Try again when it is open.",
            ));
        }
        let engine = self.clone();
        // The lock goes along, because the work goes on even if nobody waits for its answer.
        let result = run_blocking(move || {
            let result = work(&engine)?;
            *is_restarting = restarts;
            Ok(result)
        })
        .await?;
        if restarts {
            self.finish_jobs().await;
            (self.services.platform.restart)();
        }
        Ok(result)
    }

    /// For [Back up now]. Its result is that of the job, so an old problem goes away.
    pub async fn back_up_now(&self, owner: &Id) -> Result<()> {
        let now = self.now();
        self.with_db(owner, move |db| save_start(db, NAME, now))
            .await?;
        let result = self.back_up(owner, now, true).await;
        let words = result.as_ref().err().map(|error| error.message.clone());
        let ended_at = self.now();
        self.with_db(owner, move |db| match words {
            Some(words) => save_problem(db, NAME, &words),
            None => save_success(db, NAME, ended_at),
        })
        .await?;
        result
    }

    /// In both folders. What fails in one doesn't stop the other.
    async fn back_up(&self, owner: &Id, now: Timestamp, is_asked_for: bool) -> Result<()> {
        let owner = owner.clone();
        self.work_alone(false, move |engine| {
            let last = engine.with_db_here(&owner, |db| read_setting(db, &LAST_BACKUP_AT))?;
            let first = if is_asked_for || is_older(last, now, DUE_AFTER) {
                engine.back_up_here(&owner, now)
            } else {
                Ok(())
            };
            let second = engine.back_up_second(&owner);
            match (first, second) {
                (Err(first), Err(second)) => Err(AppError {
                    message: format!("{} {}", first.message, second.message),
                    ..AppError::internal(format!(
                        "{}; {}",
                        first.describe_cause(),
                        second.describe_cause()
                    ))
                }),
                (first, second) => first.and(second),
            }
        })
        .await
    }

    /// Without deleting older ones and without writing down that it was made.
    pub(super) fn copy_data(&self, now: Timestamp) -> Result<MissingFiles> {
        make_backup(&self.home, now, |target| {
            copy_into(&self.database.lock(), target)
        })
    }

    fn back_up_here(&self, owner: &Id, now: Timestamp) -> Result<()> {
        let root = self.home.join(BACKUPS);
        let missing = self
            .copy_data(now)
            .map_err(|error| explain(error, "The backup didn't work.", &root))?;
        self.with_db_here(owner, |db| save_setting(db, &LAST_BACKUP_AT, &Some(now)))?;
        log_old_ones(delete_old_backups(&root, now));
        if missing == 0 {
            return Ok(());
        }
        let (files, are_not, them) = if missing == 1 {
            ("1 stored file", "it isn't", "it")
        } else {
            (&*format!("{missing} stored files"), "they aren't", "them")
        };
        let words = format!(
            "The backup was made, but {files} couldn't be read, so {are_not} in it. Another program may be using {them}. The next backup tries again. If this stays, press \"Save a copy\" at the course's files."
        );
        Err(AppError::new(ErrorCode::Internal, &words))
    }

    /// Brings the second folder to where the first one is.
    fn back_up_second(&self, owner: &Id) -> Result<()> {
        let read = |db: &OwnerDb| {
            Ok((
                read_setting(db, &LAST_BACKUP_AT)?,
                read_setting(db, &SECOND_BACKUP)?,
            ))
        };
        let (Some(newest), Some(second)) = self.with_db_here(owner, read)? else {
            return Ok(());
        };
        if second.last_good_at == Some(newest) {
            return Ok(());
        }
        let folder = second.folder;
        check_second_folder(&self.home, &folder)
            .and_then(|()| copy_backup(&self.home, &folder, newest))
            .map_err(|error| AppError {
                code: ErrorCode::Internal,
                ..explain(
                    error,
                    "The backup in your second folder didn't work.",
                    &folder,
                )
            })?;
        log_old_ones(delete_old_backups(&folder.join(SECOND_BACKUPS), newest));
        self.with_db_here(owner, |db| {
            db.transaction(|| {
                // The student can have chosen another folder, or none, since the copy began.
                match read_setting(db, &SECOND_BACKUP)? {
                    Some(mut second) if second.folder == folder => {
                        second.last_good_at = Some(newest);
                        save_setting(db, &SECOND_BACKUP, &Some(second))
                    }
                    _ => Ok(()),
                }
            })
        })
    }

    /// `None`: no second folder any more. What is in it stays there.
    pub async fn choose_second_folder(&self, owner: &Id, path: Option<String>) -> Result<()> {
        let (engine, owner_id) = (self.clone(), owner.clone());
        let is_chosen = path.is_some();
        run_blocking(move || {
            let second = match path {
                Some(path) => {
                    let folder = read_path(&path)?;
                    check_second_folder(&engine.home, &folder)?;
                    Some(SecondBackup {
                        folder,
                        last_good_at: None,
                    })
                }
                None => None,
            };
            engine.with_db_here(&owner_id, |db| save_setting(db, &SECOND_BACKUP, &second))
        })
        .await?;
        if is_chosen {
            self.back_up_now(owner).await?;
        }
        Ok(())
    }
}

/// The backup itself is good. The next one tries again.
fn log_old_ones(result: Result<()>) {
    if let Err(error) = result {
        tracing::warn!(code = ?error.code, cause = error.describe_cause(), "old backups were not deleted");
    }
}

/// How old the last good backup of one folder is.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct BackupAge {
    pub is_second: bool,
    pub last_good_at: Option<Timestamp>,
    /// There should have been another one long ago.
    pub is_late: bool,
}

/// The app's own folder, then the second one if there is one.
pub fn read_backup_ages(db: &OwnerDb, now: Timestamp) -> Result<Vec<BackupAge>> {
    let last = read_setting(db, &LAST_BACKUP_AT)?;
    let second = read_setting(db, &SECOND_BACKUP)?;
    let ages = [
        (false, Some(last)),
        (true, second.map(|second| second.last_good_at)),
    ];
    let ages = ages.into_iter().filter_map(|(is_second, last_good_at)| {
        let last_good_at = last_good_at?;
        Some(BackupAge {
            is_second,
            last_good_at,
            is_late: last_good_at.is_some() && is_older(last_good_at, now, LATE_AFTER),
        })
    });
    Ok(ages.collect())
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct BackupSettings {
    pub folder: String,
    pub second_folder: Option<String>,
    /// When a backup was put back the last time.
    pub restored_at: Option<Timestamp>,
    /// Folders with the data from before a restore that no backup holds whole. Only the student deletes them.
    pub old_data: Vec<String>,
    /// The folder with the copies of course files that the student saved, if there are any. "Delete everything" leaves
    /// them there.
    pub saved_copies: Option<String>,
    /// What this PC doesn't have, like "Canvas token", because no backup holds it.
    /// `None`: Windows didn't open its store.
    pub missing_secrets: Option<Vec<String>>,
}

impl Engine {
    pub async fn read_backup_settings(&self, owner: &Id) -> Result<BackupSettings> {
        let home = Arc::clone(&self.home);
        let copies = self.home.join(copies_folder());
        let read = move |db: &OwnerDb| {
            let second = read_setting(db, &SECOND_BACKUP)?;
            let missing = list_missing_secrets(db).inspect_err(|error| {
                tracing::warn!(
                    cause = error.describe_cause(),
                    "the names of secrets were not checked"
                );
            });
            Ok(BackupSettings {
                folder: home.join(BACKUPS).display().to_string(),
                second_folder: second.map(|second| second.folder.display().to_string()),
                restored_at: read_setting(db, &RESTORED_AT)?,
                old_data: list_old_data(&home)?
                    .iter()
                    .map(|folder| folder.display().to_string())
                    .collect(),
                saved_copies: std::fs::read_dir(&copies)
                    .is_ok_and(|mut copies| copies.next().is_some())
                    .then(|| copies.display().to_string()),
                missing_secrets: missing
                    .ok()
                    .map(|missing| missing.into_iter().map(|secret| secret.label).collect()),
            })
        };
        self.with_db(owner, read).await
    }
}
