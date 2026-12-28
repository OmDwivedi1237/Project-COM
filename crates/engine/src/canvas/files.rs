//! The content of course files. A sync keeps only what Canvas says about a file. Its content comes when it is needed.
//! Names, types and sizes come from outside: a name is never used as a path before `make_safe_name`.
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rules::ids::Id;
use rules::sources::records::FilePayload;
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::app::Engine;
use crate::backup::backup::give_reason;
use crate::backup::export::{copies_folder, make_safe_name};
use crate::backup::files::{
    LONGEST_WAIT, copy_checked, hash_file, is_intact, refuse_links, remove, rename, try_to_remove,
};
use crate::core::database::run_blocking;
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::file_store::StoredFile;
use crate::core::owner_db::{Json, OwnerDb};
use crate::core::public_fetch::{FetchLimits, WebStream};

const LARGEST_BYTES: u64 = 100 * 1024 * 1024;
const LONGEST_DOWNLOAD: Duration = Duration::from_secs(600);
/// Below `files`, and not where whole files are. One name is enough, because one file comes at a time: the next one
/// overwrites what a stop has left.
const PARTIAL: &str = "download.partial";
const COPY: &str = "copy";

pub struct CourseFile {
    /// As Canvas has it, so never a path.
    pub name: String,
    pub stored: StoredFile,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct SavedCopy {
    /// Another one than in Canvas, if that isn't safe or is taken.
    pub name: String,
}

/// What the last sync knows.
#[derive(Deserialize)]
struct FileRow {
    title: String,
    external_id: String,
    course_external_id: String,
    payload: Json<FilePayload>,
    is_removed: bool,
    stored_sha256: Option<String>,
    stored_version: Option<String>,
}

fn find_file(db: &OwnerDb, record_id: &Id) -> Result<FileRow> {
    let sql = "SELECT record.title, record.external_id, course.external_id AS course_external_id, record.payload,
            record.removed_at IS NOT NULL AS is_removed, record.stored_sha256, record.stored_version
        FROM source_record AS record
        JOIN course ON course.owner_id = record.owner_id AND course.id = record.course_id
        WHERE record.owner_id = :owner_id AND record.id = :id AND record.kind = 'file'";
    let words = "The app doesn't know this file.";
    db.get(sql, json!({ "id": record_id }))?
        .ok_or_else(|| AppError::new(ErrorCode::NotFound, words))
}

/// Not stored, but open in Canvas.
fn refuse_to_store(what: &str) -> AppError {
    let words = format!("The app doesn't store {what}. Open it in Canvas instead.");
    AppError::new(ErrorCode::TooLargeLinkOnly, &words)
}

const TOO_LARGE: &str = "files over 100 MB";

pub(super) fn check_may_be_stored(file: &FilePayload) -> Result<()> {
    let kind = file.media_type.as_deref().unwrap_or_default();
    let kind = kind.to_ascii_lowercase();
    if kind.starts_with("video/") || kind.starts_with("audio/") {
        return Err(refuse_to_store("video or audio"));
    }
    if file.size_bytes.is_some_and(|size| size > LARGEST_BYTES) {
        return Err(refuse_to_store(TOO_LARGE));
    }
    Ok(())
}

/// A page to log in comes with the status of a good answer.
fn check_is_the_file(stream: &WebStream, row: &FileRow) -> Result<()> {
    let is_page = |kind: &str| {
        let kind = kind.split(';').next().unwrap_or_default().trim();
        ["text/html", "application/xhtml+xml"].contains(&kind.to_ascii_lowercase().as_str())
    };
    let name = row.title.to_ascii_lowercase();
    let may_be_page = match row.payload.0.media_type.as_deref() {
        Some(kind) => is_page(kind),
        None => name.ends_with(".html") || name.ends_with(".htm"),
    };
    if may_be_page || !stream.content_type.as_deref().is_some_and(is_page) {
        return Ok(());
    }
    let words = "Canvas sent a web page and not the file. Open it in Canvas instead.";
    Err(AppError::new(ErrorCode::Blocked, words))
}

impl Engine {
    /// The content of a file, whole and as the last sync saw it. Asks Canvas only if it isn't here yet, or has changed.
    pub async fn ensure_file(&self, owner: &Id, record_id: &Id) -> Result<CourseFile> {
        let (engine, owner, record_id) = (self.clone(), owner.clone(), record_id.clone());
        // On a task of its own: it goes on if nobody waits any more, so two never write at the same time.
        let work = tokio::spawn(async move {
            let _one_at_a_time = engine.downloads.lock().await;
            let find = move |db: &OwnerDb| find_file(db, &record_id).map(|row| (record_id, row));
            let (record_id, row) = engine.with_db(&owner, find).await?;
            let name = row.title.clone();
            let stored = match engine.find_stored(&owner, &row).await? {
                Some(stored) => stored,
                None => {
                    let stored = engine.download(&owner, record_id, row).await;
                    if stored.is_err() {
                        try_to_remove(&engine.files_folder().join(PARTIAL));
                    }
                    stored.map_err(|error| give_reason(error, &engine.files_folder()))?
                }
            };
            Ok(CourseFile { name, stored })
        });
        work.await.map_err(AppError::internal)?
    }

    fn files_folder(&self) -> PathBuf {
        self.home.join("data").join("files")
    }

    /// `None`: it has to come from Canvas. What is gone there stays as it was.
    async fn find_stored(&self, owner: &Id, row: &FileRow) -> Result<Option<StoredFile>> {
        let is_current = row.is_removed || row.stored_version == Some(name_version(row)?);
        let Some(sha256) = row.stored_sha256.clone().filter(|_| is_current) else {
            return Ok(None);
        };
        let stored = StoredFile {
            owner_id: owner.as_str().to_owned(),
            sha256,
        };
        let folder = self.files_folder();
        run_blocking(move || {
            let mut wait = LONGEST_WAIT;
            let is_whole = is_intact(&folder, &stored.path()?, &stored.sha256, &mut wait)?;
            Ok(is_whole.then_some(stored))
        })
        .await
    }

    async fn download(&self, owner: &Id, record_id: Id, row: FileRow) -> Result<StoredFile> {
        check_may_be_stored(&row.payload.0)?;
        let source = self.open_canvas(owner).await?;
        let limits = FetchLimits {
            max_bytes: LARGEST_BYTES,
            timeout: LONGEST_DOWNLOAD,
        };
        let opened = source.open_file(&row.course_external_id, &row.external_id, limits);
        let (size, stream) = opened.await.map_err(explain_too_large)?;
        check_is_the_file(&stream, &row)?;
        let partial = self.files_folder().join(PARTIAL);
        let received = receive(stream, partial).await.map_err(explain_too_large)?;
        // An answer without a length can end anywhere, and nobody notices.
        if size.is_some_and(|size| size != received) {
            let words = "The file didn't arrive whole. Try again.";
            return Err(AppError::new(ErrorCode::Offline, words));
        }
        let owner = owner.clone();
        // Not while a backup copies the files.
        self.work_alone(false, move |engine| {
            engine.keep_download(&owner, &record_id, &row, received)
        })
        .await
    }

    /// The new content takes its place first, and the old one goes last. So a stop in between loses nothing.
    fn keep_download(&self, owner: &Id, id: &Id, row: &FileRow, size: u64) -> Result<StoredFile> {
        let folder = self.files_folder();
        let partial = folder.join(PARTIAL);
        let stored = StoredFile {
            owner_id: owner.as_str().to_owned(),
            sha256: hash_file(&partial)?,
        };
        let place = stored.path()?;
        refuse_links(&folder, &place)?;
        let target = folder.join(&place);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        rename(&partial, &target)?;
        // shortcut: a stop right here leaves content that no row knows, until the same content comes again. When the disk
        // fills up from it, delete at the start what no row names.
        let file = json!({ "sha256": stored.sha256, "size": size, "media_type": row.payload.0.media_type,
            "name": row.title, "now": self.now() });
        let record = json!({ "sha256": stored.sha256, "id": id, "version": name_version(row)? });
        self.with_db_here(owner, |db| {
            db.transaction(|| {
                let sql = "INSERT INTO stored_file
                    (owner_id, sha256, size_bytes, media_type, original_name, created_at)
                    VALUES (:owner_id, :sha256, :size, :media_type, :name, :now) ON CONFLICT DO NOTHING";
                db.run(sql, file)?;
                let sql = "UPDATE source_record SET stored_sha256 = :sha256, stored_version = :version
                    WHERE owner_id = :owner_id AND id = :id";
                db.run(sql, record)
            })
        })?;
        let old = row.stored_sha256.clone();
        if let Some(sha256) = old.filter(|old| *old != stored.sha256) {
            let old = StoredFile {
                sha256,
                ..stored.clone()
            };
            if let Err(error) = self.drop_unused(owner, &old) {
                let cause = error.describe_cause();
                tracing::warn!(cause, "the old content of a file was not deleted");
            }
        }
        Ok(stored)
    }

    fn drop_unused(&self, owner: &Id, old: &StoredFile) -> Result<()> {
        let sql =
            "DELETE FROM stored_file WHERE owner_id = :owner_id AND sha256 = :sha256 AND NOT EXISTS
            (SELECT 1 FROM source_record WHERE owner_id = :owner_id AND stored_sha256 = :sha256)";
        let params = json!({ "sha256": old.sha256 });
        match self.with_db_here(owner, |db| db.run(sql, params))? {
            0 => Ok(()),
            _ => remove(&self.files_folder().join(old.path()?)),
        }
    }

    /// Into `copies_folder`, which then opens. The file itself never does.
    pub async fn save_copy(&self, owner: &Id, record_id: &Id) -> Result<SavedCopy> {
        let file = self.ensure_file(owner, record_id).await?;
        self.work_alone(false, move |engine| {
            let folder = engine.home.join(copies_folder());
            let copy = engine.files_folder().join(COPY);
            let made = engine.make_copy(&file, &copy);
            try_to_remove(&copy);
            let name = made.map_err(|error| give_reason(error, &folder))?;
            (engine.services.platform.open_folder)(&folder).map_err(|error| AppError {
                message: format!(
                    "The copy is there, but its folder didn't open: {}",
                    folder.display()
                ),
                ..error
            })?;
            Ok(SavedCopy { name })
        })
        .await
    }

    /// It gets its mark before it gets to where the student finds it.
    fn make_copy(&self, file: &CourseFile, copy: &Path) -> Result<String> {
        let (files, place) = (self.files_folder(), file.stored.path()?);
        let mut wait = LONGEST_WAIT;
        let to = (&*files, Path::new(COPY));
        if !copy_checked((&files, &place), to, &file.stored.sha256, &mut wait)? {
            return Err(AppError::internal("a stored file is gone"));
        }
        (self.services.platform.mark_from_internet)(copy).map_err(|error| AppError {
            message: "Windows couldn't mark the copy as a file from the internet, so the app didn't save it. Open it in Canvas instead.".to_owned(),
            ..error
        })?;
        let inside = copies_folder();
        refuse_links(&self.home, &inside)?;
        let folder = self.home.join(inside);
        fs::create_dir_all(&folder)?;
        give_name(copy, &folder, &make_safe_name(&file.name))
    }
}

/// Of the file that the last sync saw. If Canvas has a newer one by now, the next sync tells, and it comes again.
fn name_version(row: &FileRow) -> Result<String> {
    let file = &row.payload.0;
    serde_json::to_string(&(file.size_bytes, file.updated_at)).map_err(AppError::internal)
}

fn explain_too_large(error: AppError) -> AppError {
    match error.code {
        ErrorCode::TooLarge => refuse_to_store(TOO_LARGE),
        _ => error,
    }
}

/// Gives back how many bytes really came.
async fn receive(mut stream: WebStream, partial: PathBuf) -> Result<u64> {
    let create = move || {
        if let Some(folder) = partial.parent() {
            fs::create_dir_all(folder)?;
        }
        Ok(File::create(partial)?)
    };
    let mut file = run_blocking(create).await?;
    let mut received = 0;
    while let Some(chunk) = stream.next_chunk().await? {
        received += chunk.len() as u64;
        file = run_blocking(move || {
            file.write_all(&chunk)?;
            Ok(file)
        })
        .await?;
    }
    run_blocking(move || Ok(file.sync_all()?)).await?;
    Ok(received)
}

/// `Reading.pdf`, or `Reading (2).pdf`. A second name for the same file, because a rename would overwrite one of the
/// student.
fn give_name(copy: &Path, folder: &Path, name: &str) -> Result<String> {
    let (start, ending) = name.rfind('.').map_or((name, ""), |dot| name.split_at(dot));
    let numbered = (2..).map(|number| format!("{start} ({number}){ending}"));
    for name in std::iter::once(name.to_owned()).chain(numbered) {
        match fs::hard_link(copy, folder.join(&name)) {
            Ok(()) => return Ok(name),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
    Err(AppError::internal("no name is free"))
}
