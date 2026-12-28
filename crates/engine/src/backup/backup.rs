//! One backup: a folder with the database and `manifest.json`, and beside it the stored files of all backups.
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::path::Path;

use jiff::Timestamp;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::files::{
    LONGEST_WAIT, MANIFEST, build_folder, copy_checked, hash_file, is_intact, is_link, is_refused,
    is_stamp, is_there, list_finished, list_folders, refuse_links, remove, remove_finished,
    write_whole,
};
use super::stops::pass_step;
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::file_store::StoredFile;

/// In the data folder.
pub const BACKUPS: &str = "backups";
/// In a folder that the student picked, so that nothing of theirs lies between ours.
pub const SECOND_BACKUPS: &str = "study-app-backups";
pub const DATABASE: &str = "app.db";
pub const FILES: &str = "files";
const FORMAT_VERSION: u32 = 1;
const KEPT: usize = 14;

/// The last thing that is written. It says what belongs to the backup.
#[derive(Serialize, Deserialize)]
pub struct Manifest {
    pub format_version: u32,
    pub schema_version: u32,
    pub app_version: String,
    pub made_at: Timestamp,
    pub database_sha256: String,
    pub files: Vec<StoredFile>,
}

/// How many stored files could not be copied, because they are gone, were changed or are held by another program.
pub type MissingFiles = usize;

/// `connection` is asked only for the copy of the database, so its lock is free while files are copied.
/// Deletes no older backup.
pub fn make_backup(
    home: &Path,
    now: Timestamp,
    copy_database: impl FnOnce(&Path) -> Result<()>,
) -> Result<MissingFiles> {
    let (_, missing) = build_folder(home, BACKUPS, now, |partial| {
        pass_step(home, "partial folder");
        let database = partial.join(DATABASE);
        copy_database(&database)?;
        OpenOptions::new().write(true).open(&database)?.sync_all()?;
        let (schema_version, wanted) = check_database(&database)?;
        pass_step(home, "database");

        let count = wanted.len();
        let source = home.join("data").join(FILES);
        let files = copy_files(&source, (home, Path::new(BACKUPS)), wanted, false)?;
        let missing = count - files.len();
        pass_step(home, "files");
        let manifest = Manifest {
            format_version: FORMAT_VERSION,
            schema_version,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            made_at: now,
            database_sha256: hash_file(&database)?,
            files,
        };
        write_manifest(partial, &manifest)?;
        pass_step(home, "manifest");
        Ok(missing)
    })?;
    pass_step(home, "rename");
    Ok(missing)
}

pub fn copy_into(connection: &Connection, target: &Path) -> Result<()> {
    let target = target
        .to_str()
        .ok_or_else(|| AppError::internal("the data folder has a name that is no text"))?;
    connection.execute("VACUUM INTO ?1", [target])?;
    Ok(())
}

/// If it fails, the migration doesn't run, and the start says why.
pub fn copy_before_migration(home: &Path, connection: &Connection, now: Timestamp) -> Result<()> {
    let made = make_backup(home, now, |target| copy_into(connection, target));
    made.map(drop).map_err(|error| {
        let start = "This version of the app has to change your data, and it couldn't make a copy first. Nothing was changed.";
        explain(error, start, &home.join(BACKUPS))
    })
}

/// SQLite's own check. Gives back the number of the last migration, and the stored files that the rows name.
pub fn check_database(file: &Path) -> Result<(u32, Vec<StoredFile>)> {
    let connection = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let result: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result != "ok" {
        let damaged = rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT);
        return Err(rusqlite::Error::SqliteFailure(damaged, None).into());
    }
    let version = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let mut statement =
        connection.prepare("SELECT owner_id, sha256 FROM stored_file ORDER BY owner_id, sha256")?;
    let files = statement.query_map([], |row| {
        let (owner_id, sha256) = (row.get(0)?, row.get(1)?);
        Ok(StoredFile { owner_id, sha256 })
    })?;
    Ok((version, files.collect::<rusqlite::Result<_>>()?))
}

/// Into `files` of a folder of backups. Gives back those that are there now, whole. One that was there already can be
/// damaged, so it is read, and copied again if it is.
/// shortcut: in the second folder only the length is compared, because a cloud drive would download every file each
/// day. A restore checks the hash. Read them there from time to time if files ever break without changing their length.
fn copy_files(
    source: &Path,
    (base, root): (&Path, &Path),
    wanted: Vec<StoredFile>,
    is_second: bool,
) -> Result<Vec<StoredFile>> {
    let mut there = Vec::new();
    let mut wait = LONGEST_WAIT;
    for file in wanted {
        let path = file.path()?;
        let target = root.join(FILES).join(&path);
        let present = fs::symlink_metadata(base.join(&target)).ok();
        let present = present.filter(|data| data.is_file());
        refuse_links(base, &target)?;
        let is_good = match &present {
            None => false,
            Some(data) if is_second => {
                fs::metadata(source.join(&path)).is_ok_and(|first| first.len() == data.len())
            }
            Some(_) => is_intact(base, &target, &file.sha256, &mut wait)?,
        };
        if is_good {
            there.push(file);
            continue;
        }
        match copy_checked((source, &path), (base, &target), &file.sha256, &mut wait) {
            Ok(true) => there.push(file),
            Ok(false) => {}
            // One file that can't be replaced doesn't stop the backup of all others.
            Err(error) if !is_second && present.is_some() && is_refused(&error) => {
                tracing::warn!(cause = error.describe_cause(), "a file was not replaced");
            }
            Err(error) => return Err(error),
        }
    }
    Ok(there)
}

fn write_manifest(folder: &Path, manifest: &Manifest) -> Result<()> {
    let text = serde_json::to_vec_pretty(manifest).map_err(AppError::internal)?;
    write_whole(&folder.join(MANIFEST), &text)
}

/// Everything in it comes from outside. The names of the files are checked by `StoredFile::path`.
pub fn read_manifest(folder: &Path) -> Result<Manifest> {
    let file = folder.join(MANIFEST);
    if is_link(&file) || !file.is_file() {
        return Err(AppError::new(
            ErrorCode::BadRequest,
            "This folder is no backup of this app. Choose one that has a date as its name and manifest.json in it.",
        ));
    }
    let manifest: Value = serde_json::from_slice(&fs::read(file)?).map_err(|_| refuse_damaged())?;
    if manifest["format_version"].as_u64() > Some(FORMAT_VERSION.into()) {
        return Err(refuse_newer());
    }
    // The words of this error can quote the file, so they are not passed on.
    serde_json::from_value(manifest).map_err(|_| refuse_damaged())
}

pub fn refuse_damaged() -> AppError {
    AppError::new(
        ErrorCode::BadRequest,
        "This backup is damaged or not complete. Choose another one.",
    )
}

pub fn refuse_newer() -> AppError {
    AppError::new(
        ErrorCode::BadRequest,
        "This backup was made by a newer version of the app. Install the newest version, then restore it.",
    )
}

/// The backup of the first folder that was made at this moment, once more in the folder that the student picked.
pub fn copy_backup(home: &Path, second: &Path, made_at: Timestamp) -> Result<()> {
    let source = home.join(BACKUPS);
    let mut newest = None;
    for folder in list_finished(&source)? {
        // One that can't be read is not the one that was just made.
        newest = read_manifest(&folder)
            .ok()
            .filter(|manifest| manifest.made_at == made_at)
            .map(|manifest| (folder, manifest))
            .or(newest);
    }
    let Some((folder, manifest)) = newest else {
        let words = format!(
            "The newest backup is no longer in {}. Press Back up now.",
            source.display()
        );
        return Err(AppError::new(ErrorCode::Internal, &words));
    };

    build_folder(second, SECOND_BACKUPS, made_at, |partial| {
        let database = Path::new(DATABASE);
        let is_copied = copy_checked(
            (&folder, database),
            (partial, database),
            &manifest.database_sha256,
            &mut { LONGEST_WAIT },
        )?;
        let files = copy_files(
            &source.join(FILES),
            (second, Path::new(SECOND_BACKUPS)),
            manifest.files.clone(),
            true,
        )?;
        if !is_copied || files.len() != manifest.files.len() {
            let words = format!(
                "The newest backup in {} is damaged. Press Back up now to make a new one.",
                source.display()
            );
            return Err(AppError::new(ErrorCode::Internal, &words));
        }
        write_manifest(partial, &manifest)
    })
    .map(drop)
}

/// Keeps the newest 14 and the one that was just made, which isn't the newest if the clock was ever wrong.
pub fn delete_old_backups(root: &Path, just_made_at: Timestamp) -> Result<()> {
    let mut is_all_read = true;
    let mut backups = Vec::new();
    let mut needed = BTreeSet::new();
    for (name, folder) in list_folders(root)? {
        let has_our_name = is_stamp(&name);
        // One that the student renamed is still a backup. It is theirs now, so it stays, with its files.
        if !has_our_name && !is_there(&folder.join(MANIFEST)) {
            continue;
        }
        match read_manifest(&folder) {
            Ok(manifest) if has_our_name => {
                backups.push((manifest.made_at, folder, manifest.files))
            }
            Ok(manifest) => needed.extend(manifest.files),
            Err(_) => is_all_read = false,
        }
    }
    backups.sort_by(|one, other| other.cmp(one));
    for (index, (made_at, folder, files)) in backups.into_iter().enumerate() {
        if index < KEPT || made_at == just_made_at {
            needed.extend(files);
        } else {
            remove_finished(&folder)?;
        }
    }
    // Nobody knows which files the others need.
    if is_all_read {
        delete_files_except(root, &needed)?;
    }
    Ok(())
}

/// Only what has the name of a stored file, and then the folders that are empty. Nothing if `root` is a link.
pub fn delete_files_except(root: &Path, needed: &BTreeSet<StoredFile>) -> Result<()> {
    if is_link(root) {
        return Ok(());
    }
    let files = root.join(FILES);
    for (owner_id, owner_folder) in list_folders(&files)? {
        for (start, folder) in list_folders(&owner_folder)? {
            for entry in fs::read_dir(&folder)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let (sha256, is_partial) = match name.strip_suffix(".partial") {
                    Some(sha256) => (sha256.to_owned(), true),
                    None => (name, false),
                };
                let file = StoredFile {
                    owner_id: owner_id.clone(),
                    sha256,
                };
                let is_ours = file.path().is_ok() && file.sha256.starts_with(&start);
                if is_ours && (is_partial || !needed.contains(&file)) {
                    remove(&entry.path())?;
                }
            }
            remove_if_empty(&folder);
        }
        remove_if_empty(&owner_folder);
    }
    remove_if_empty(&files);
    Ok(())
}

pub fn remove_if_empty(folder: &Path) {
    // An error means that something is still in it.
    let _ = fs::remove_dir(folder);
}

/// `start` says what didn't work. After it come the reason and one way to fix it.
pub fn explain(error: AppError, start: &str, folder: &Path) -> AppError {
    let error = give_reason(error, folder);
    AppError {
        message: format!("{start} {}", error.message),
        ..error
    }
}

/// Words for an error that has none of its own yet. `folder` is where it happened.
pub fn give_reason(error: AppError, folder: &Path) -> AppError {
    if error.has_own_words() {
        return error;
    }
    let folder = folder.display();
    let message = if error.is_database_damaged() {
        "The app's database is damaged. Restore a backup in Settings.".to_owned()
    } else if error.is_disk_full() {
        format!("The disk with {folder} is full. Free some space, then try again.")
    } else {
        format!(
            "The app can't read or write in {folder}. Check that the folder is there and that you may write to it, then try again."
        )
    };
    AppError { message, ..error }
}
