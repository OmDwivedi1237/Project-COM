//! Checks a backup and lays it ready as `data.new`. The next start puts it in place, see `pending.rs`.
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use rules::ids::Id;

use super::backup::{
    DATABASE, FILES, Manifest, check_database, explain, give_reason, read_manifest, refuse_damaged,
    refuse_newer,
};
use super::files::{LONGEST_WAIT, copy_checked, find_free_name, is_intact, make_stamp, remove};
use super::pending::{DAMAGED, DataFolders, Pending, refuse_unknown_old_data, write_pending};
use super::schema::has_our_schema;
use super::second_folder::read_path;
use super::stops::pass_step;
use crate::app::Engine;
use crate::core::database::{Database, MIGRATIONS};
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::settings::{
    APPROVED_PHONE, LAST_BACKUP_AT, PHONE_ACCESS, RESTORED_AT, SECOND_BACKUP, START_WITH_WINDOWS,
    SecondBackup, read_setting,
};

impl Engine {
    /// Ends with a restart. An error means that everything is as it was.
    pub async fn restore(&self, owner: &Id, path: String) -> Result<()> {
        let owner = owner.clone();
        self.work_alone(true, move |engine| {
            engine
                .prepare_restore(&owner, &path)
                .map_err(|error| explain(error, "Nothing was restored.", &engine.home))
        })
        .await
    }

    fn prepare_restore(&self, owner: &Id, path: &str) -> Result<()> {
        let home = &*self.home;
        let folders = DataFolders::new(home);
        refuse_unknown_old_data(&folders)?;
        let folder = read_path(path)?;
        for left in [&folders.new, &folders.gone, &folders.bad] {
            remove(left)?;
        }
        let manifest = check_backup(&folder).map_err(|error| give_reason(error, &folder))?;
        pass_step(home, "checked");
        let prepared = self.prepare_new_data(owner, &folder, &manifest, &folders.new);
        if prepared.is_err()
            && let Err(error) = remove(&folders.new)
        {
            // The next start does it.
            tracing::warn!(cause = error.describe_cause(), "data.new was not deleted");
        }
        prepared
    }

    /// No start opens `new` before `pending.json` is there, and by then it holds the choices of today.
    fn prepare_new_data(
        &self,
        owner: &Id,
        folder: &Path,
        manifest: &Manifest,
        new: &Path,
    ) -> Result<()> {
        let home = &*self.home;
        let database = copy_database(folder, manifest, new)?;
        pass_step(home, "database of data.new");

        let now = self.now();
        let (is_all_saved, choices) = match self.copy_data(now) {
            Ok(missing) => {
                let choices = ChoicesOfThisPc {
                    last_backup_at: Some(now),
                    ..self.read_choices_of_this_pc(owner)?
                };
                (missing == 0, choices)
            }
            // The student restores because of that.
            Err(error) if error.is_database_damaged() => {
                let choices = self.read_choices_of_this_pc(owner);
                (false, choices.unwrap_or_default())
            }
            Err(error) => return Err(error),
        };
        // Then the data of now is the only copy of something, and the next start puts it aside.
        let kept_as = if is_all_saved {
            None
        } else {
            let name = format!("{DAMAGED}{}", make_stamp(now));
            Some(find_free_name(home, &name)?)
        };
        pass_step(home, "safety backup");
        keep_choices_of_this_pc(&database, now, &choices)?;
        pass_step(home, "choices of this PC");
        copy_files(folder, manifest, new)?;
        pass_step(home, "data.new");
        write_pending(home, &Pending::Restore { kept_as })
    }

    fn read_choices_of_this_pc(&self, owner: &Id) -> Result<ChoicesOfThisPc> {
        self.with_db_here(owner, |db| {
            Ok(ChoicesOfThisPc {
                last_backup_at: read_setting(db, &LAST_BACKUP_AT)?,
                second_backup: read_setting(db, &SECOND_BACKUP)?,
                start_with_windows: Some(read_setting(db, &START_WITH_WINDOWS)?),
            })
        })
    }
}

/// What is true today. In the backup it can be long out of date, or of another PC.
#[derive(Default)]
struct ChoicesOfThisPc {
    last_backup_at: Option<Timestamp>,
    second_backup: Option<SecondBackup>,
    /// Empty if nobody can read it any more.
    start_with_windows: Option<bool>,
}

/// The stored files are beside the backup, once for all of them.
fn find_root(folder: &Path) -> Result<&Path> {
    folder.parent().ok_or_else(refuse_damaged)
}

/// Before anything is changed. Everything in the folder comes from outside, so its database isn't opened there.
fn check_backup(folder: &Path) -> Result<Manifest> {
    let manifest = read_manifest(folder)?;
    if manifest.schema_version as usize > MIGRATIONS.len() {
        return Err(refuse_newer());
    }
    let root = find_root(folder)?;
    let mut wait = LONGEST_WAIT;
    let sha256 = &manifest.database_sha256;
    let mut is_whole = is_intact(folder, Path::new(DATABASE), sha256, &mut wait);
    for file in &manifest.files {
        let path = file.path().map_err(|_| refuse_damaged())?;
        if is_whole.as_ref().is_ok_and(|is_whole| *is_whole) {
            is_whole = is_intact(root, &Path::new(FILES).join(path), &file.sha256, &mut wait);
        }
    }
    let is_whole = is_whole.map_err(|error| AppError {
        code: ErrorCode::BadRequest,
        ..error
    })?;
    if is_whole {
        Ok(manifest)
    } else {
        Err(refuse_damaged())
    }
}

/// Into a new folder, where nothing foreign lies beside it, and only there it is opened.
fn copy_database(folder: &Path, manifest: &Manifest, target: &Path) -> Result<PathBuf> {
    fs::create_dir(target)?;
    let name = Path::new(DATABASE);
    let sha256 = &manifest.database_sha256;
    if !copy_checked((folder, name), (target, name), sha256, &mut {
        LONGEST_WAIT
    })? {
        return Err(refuse_damaged());
    }
    let database = target.join(name);
    let expected = manifest.schema_version;
    let is_ours = has_our_schema(&database, expected as usize)
        .and_then(|is_ours| Ok(is_ours && check_database(&database)?.0 == expected))
        .map_err(|error| AppError {
            source: error.source,
            ..refuse_damaged()
        })?;
    if expected == 0 || !is_ours {
        return Err(refuse_damaged());
    }
    Ok(database)
}

/// Checks every hash once more, because these are the bytes that count.
fn copy_files(folder: &Path, manifest: &Manifest, target: &Path) -> Result<()> {
    let root = find_root(folder)?;
    let mut wait = LONGEST_WAIT;
    for file in &manifest.files {
        let path = Path::new(FILES).join(file.path()?);
        if !copy_checked((root, &path), (target, &path), &file.sha256, &mut wait)? {
            return Err(refuse_damaged());
        }
    }
    Ok(())
}

/// Else a phone that lost its access would have it again, and scores would go to a folder that the student gave up.
fn keep_choices_of_this_pc(database: &Path, now: Timestamp, today: &ChoicesOfThisPc) -> Result<()> {
    // Migrated first: a later migration could rename a setting, and an old choice would come back under its new name.
    let database = Database::open(database, &MIGRATIONS, |_| Ok(()))?;
    let mut connection = database.lock();
    let transaction = connection.transaction()?;
    transaction.execute(
        "DELETE FROM setting WHERE key IN (?1, ?2, ?3, ?4, ?5)",
        [
            PHONE_ACCESS.key,
            APPROVED_PHONE.key,
            SECOND_BACKUP.key,
            LAST_BACKUP_AT.key,
            START_WITH_WINDOWS.key,
        ],
    )?;
    let restored_at = serde_json::to_string(&now).map_err(AppError::internal)?;
    transaction.execute(
        "INSERT INTO setting (owner_id, key, value) SELECT id, ?1, ?2 FROM owner WHERE true
         ON CONFLICT (owner_id, key) DO UPDATE SET value = excluded.value",
        [RESTORED_AT.key, &restored_at],
    )?;
    let choices = [
        (
            LAST_BACKUP_AT.key,
            serde_json::to_string(&today.last_backup_at),
        ),
        (
            SECOND_BACKUP.key,
            serde_json::to_string(&today.second_backup),
        ),
        (
            START_WITH_WINDOWS.key,
            serde_json::to_string(&today.start_with_windows.unwrap_or(true)),
        ),
    ];
    for (key, value) in choices {
        // The owner of this PC is the first one, see `find_or_make_owner`.
        transaction.execute(
            "INSERT INTO setting (owner_id, key, value) SELECT id, ?1, ?2 FROM owner ORDER BY rowid LIMIT 1",
            [key, &value.map_err(AppError::internal)?],
        )?;
    }
    transaction.execute("UPDATE job_run SET last_error = NULL", [])?;
    // It was about the token of then. The one on this PC can be right, and the next sync asks Canvas whose it is.
    transaction.execute("UPDATE connection SET last_problem = NULL", [])?;
    Ok(transaction.commit()?)
}
