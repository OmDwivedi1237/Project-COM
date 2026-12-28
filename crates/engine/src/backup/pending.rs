//! What a restart is for, and how the next start finishes it or takes it back. `pending.json` goes last, so a stop at
//! any line is seen by the start after it.
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use rules::ids::Id;
use serde::{Deserialize, Serialize};

use super::backup::{DATABASE, check_database, copy_before_migration};
use super::files::{is_stamp, is_there, list_folders, remove, rename, try_to_remove, write_whole};
use super::stops::pass_step;
use crate::core::database::{Database, MIGRATIONS};
use crate::core::errors::{AppError, ErrorCode, Result};

const PENDING: &str = "pending.json";
/// Beside `data`: what was there before a restore and couldn't be read. The student may still want it.
pub const DAMAGED: &str = "data.damaged-";

pub fn list_old_data(home: &Path) -> Result<Vec<PathBuf>> {
    let mut folders = list_folders(home)?;
    folders.retain(|(name, _)| name.strip_prefix(DAMAGED).is_some_and(is_stamp));
    Ok(folders.into_iter().map(|(_, path)| path).collect())
}

/// `{ "do": "restore" }`
#[derive(Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Pending {
    Restore {
        /// Where the data from before goes, if the backup of it doesn't hold everything.
        kept_as: Option<PathBuf>,
    },
    Delete {
        with_backups: bool,
        second_folder: Option<PathBuf>,
        /// Where folders of the app lead that are links. What is there isn't deleted, and the student is told.
        behind_links: Vec<PathBuf>,
    },
}

/// What the student should know about this start.
#[derive(Default)]
pub struct StartNews {
    /// The app itself asked for the restart, so its window opens again.
    pub is_after_restart: bool,
    pub problem: Option<String>,
}

/// Where the data is on its way from one to the other.
pub struct DataFolders {
    pub data: PathBuf,
    /// The restored data, until the next start.
    pub new: PathBuf,
    /// The data before the restore, until the new one could be opened.
    pub old: PathBuf,
    /// The old data that isn't needed any more, and may be half deleted.
    pub gone: PathBuf,
    /// The restored data that couldn't be opened.
    pub bad: PathBuf,
}

impl DataFolders {
    pub fn new(home: &Path) -> Self {
        Self {
            data: home.join("data"),
            new: home.join("data.new"),
            old: home.join("data.old"),
            gone: home.join("data.gone"),
            bad: home.join("data.bad"),
        }
    }
}

pub fn write_pending(home: &Path, pending: &Pending) -> Result<()> {
    let text = serde_json::to_vec(pending).map_err(AppError::internal)?;
    write_whole(&home.join(PENDING), &text)?;
    pass_step(home, PENDING);
    Ok(())
}

pub fn read_pending(home: &Path) -> Result<Option<Pending>> {
    let file = home.join(PENDING);
    if !is_there(&file) {
        return Ok(None);
    }
    let pending = fs::read(&file)
        .map_err(AppError::from)
        .and_then(|text| serde_json::from_slice(&text).map_err(AppError::internal));
    pending.map(Some).map_err(|error| AppError {
        message: format!(
            "The app can't read what it had to finish after the restart. Nothing was changed. Delete the file {}, then start the app again.",
            file.display()
        ),
        ..error
    })
}

pub fn delete_pending(home: &Path) -> Result<()> {
    remove(&home.join(PENDING))?;
    pass_step(home, "pending.json deleted");
    Ok(())
}

/// Opens the data, after a restore the restored one. `finish_deletion` ran before.
pub fn open_data(home: &Path, now: Timestamp, news: &mut StartNews) -> Result<(Database, Id)> {
    let folders = DataFolders::new(home);
    let Some(Pending::Restore { kept_as }) = read_pending(home)? else {
        // Without the file nobody knows any more that a restore was going on.
        if !is_there(&folders.data) && is_there(&folders.old) {
            rename(&folders.old, &folders.data)?;
        }
        if is_there(&folders.data) {
            try_to_remove(&folders.new);
        }
        // Something held them when they should have gone. Without the file they mean nothing.
        try_to_remove(&folders.gone);
        try_to_remove(&folders.bad);
        return open_present(home, now);
    };
    news.is_after_restart = true;
    if is_there(&folders.new) {
        if is_there(&folders.data) {
            rename(&folders.data, &folders.old)?;
            pass_step(home, "data to data.old");
        }
        rename(&folders.new, &folders.data)?;
        pass_step(home, "data.new to data");
    }
    if is_there(&folders.old) && !is_there(&folders.bad) {
        match open_restored(home, now) {
            Ok(opened) => {
                pass_step(home, "opened");
                match kept_as {
                    Some(kept) => {
                        rename(&folders.old, &kept)?;
                        pass_step(home, "data.old put aside");
                    }
                    None => {
                        rename(&folders.old, &folders.gone)?;
                        pass_step(home, "data.old to data.gone");
                    }
                }
                clean_up(home, &folders)?;
                return Ok(opened);
            }
            Err(error) => {
                tracing::error!(
                    cause = error.describe_cause(),
                    "a restored backup didn't open"
                );
                news.problem = Some(explain_failed_restore(&error));
                pass_step(home, "not opened");
                rename(&folders.data, &folders.bad)?;
                pass_step(home, "data to data.bad");
            }
        }
    }
    if is_there(&folders.bad) && news.problem.is_none() {
        // The reason was lost when the start before this one was cut off.
        news.problem = Some(explain_failed_restore(&AppError::internal("unknown")));
    }
    if is_there(&folders.old) {
        rename(&folders.old, &folders.data)?;
        pass_step(home, "data.old to data");
    }
    clean_up(home, &folders)?;
    open_present(home, now)
}

/// The restore is over by now, one way or the other. So a folder that something holds doesn't stop the start.
fn clean_up(home: &Path, folders: &DataFolders) -> Result<()> {
    let (rubbish, step) = if is_there(&folders.bad) {
        (&folders.bad, "data.bad deleted")
    } else {
        (&folders.gone, "data.gone deleted")
    };
    if let Err(error) = remove(rubbish) {
        tracing::warn!(
            cause = error.describe_cause(),
            "old data was not deleted, the next start tries again"
        );
    }
    pass_step(home, step);
    delete_pending(home)
}

pub fn explain_failed_restore(error: &AppError) -> String {
    let (reason, help) = if error.is_disk_full() {
        (
            "The disk is full",
            "Free some space, then restore the backup again.",
        )
    } else {
        ("The backup couldn't be opened", "Try another backup.")
    };
    format!("{reason}, so nothing was restored and your data is as it was before. {help}")
}

fn open_present(home: &Path, now: Timestamp) -> Result<(Database, Id)> {
    let data = home.join("data");
    fs::create_dir_all(&data)?;
    let copy = |connection: &_| copy_before_migration(home, connection, now);
    let database = Database::open(&data.join(DATABASE), &MIGRATIONS, copy)?;
    let owner = database.find_or_make_owner(now)?;
    Ok((database, owner))
}

/// An error leaves nothing open. Older data is migrated without a copy: the backup it came from is still there.
fn open_restored(home: &Path, now: Timestamp) -> Result<(Database, Id)> {
    let file = home.join("data").join(DATABASE);
    // Else a missing or empty file would become new, empty data.
    check_database(&file)?;
    let database = Database::open(&file, &MIGRATIONS, |_| Ok(()))?;
    let owner = database.find_or_make_owner(now)?;
    Ok((database, owner))
}

/// A folder that only a restore makes, though no restore is going on. It may hold the only copy of something.
pub fn refuse_unknown_old_data(folders: &DataFolders) -> Result<()> {
    if is_there(&folders.old) {
        let words = format!(
            "There is already a folder {}, and it may hold data of yours. Move it to another place, then try again.",
            folders.old.display()
        );
        return Err(AppError::new(ErrorCode::Conflict, &words));
    }
    Ok(())
}
