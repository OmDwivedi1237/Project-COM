//! The folder that the student picks for the second copy, such as one of a cloud drive.
use std::fs;
use std::path::{Component, Path, PathBuf, Prefix, absolute};

use super::backup::SECOND_BACKUPS;
use super::files::refuse_links;
use crate::core::errors::{AppError, ErrorCode, Result};

fn refuse(words: &str) -> AppError {
    AppError::new(ErrorCode::BadRequest, words)
}

/// A path that somebody typed or pasted, perhaps with the quotes that Explorer puts around it.
pub fn read_path(text: &str) -> Result<PathBuf> {
    let typed = Path::new(text.trim().trim_matches('"'));
    let words = "Enter a full path on a drive of this PC, such as D:\\Backups. A network folder doesn't work here.";
    if !typed.is_absolute() {
        return Err(refuse(words));
    }
    // Resolves `..`, and gives names like NUL a form that is no drive.
    let path = absolute(typed)?;
    if is_on_drive(&path) {
        Ok(path)
    } else {
        Err(refuse(words))
    }
}

/// `D:\Backups`, as `read_path` gives it back. Never touches the disk or the network, so it is asked before anything
/// that does. Not a path with `\\?\` either, where Windows takes `..` and odd names as they are.
pub fn is_on_drive(path: &Path) -> bool {
    path.is_absolute()
        && matches!(find_prefix(path), Some(Prefix::Disk(_)))
        && absolute(path).is_ok_and(|resolved| resolved == path)
}

/// `C:`, `\\server\share` and the like.
fn find_prefix(path: &Path) -> Option<Prefix<'_>> {
    match path.components().next()? {
        Component::Prefix(prefix) => Some(prefix.kind()),
        _ => None,
    }
}

/// Also before each use, because a drive can be gone by then.
pub fn check_second_folder(home: &Path, folder: &Path) -> Result<()> {
    if !folder.is_dir() {
        let words = format!(
            "The folder {} isn't there. Check the path, and that its drive is connected and running.",
            folder.display()
        );
        return Err(refuse(&words));
    }
    let resolve = |path: &Path| {
        fs::canonicalize(path).or_else(|error| {
            // Some drives that a program makes, like those of cloud drives, can't say where they really are.
            tracing::warn!(cause = %error, "a folder could not be resolved");
            absolute(path)
        })
    };
    // Follows links, so a drive letter of a network folder and a junction into our own data are seen here.
    let (resolved, home) = (resolve(folder)?, resolve(home)?);
    let is_on_drive = matches!(
        find_prefix(&resolved),
        Some(Prefix::Disk(_) | Prefix::VerbatimDisk(_))
    );
    if !is_on_drive {
        return Err(refuse(
            "This folder is in the network. Choose one on a drive of this PC.",
        ));
    }
    if resolved.starts_with(&home) {
        return Err(refuse(
            "This folder is inside the app's own data folder. Choose one outside of it, or a damaged disk takes both.",
        ));
    }
    try_to_write(folder).map_err(|error| {
        if error.has_own_words() {
            return error;
        }
        let words = format!(
            "The app can't write in {}. Choose a folder that you may write to, or free some space there.",
            folder.display()
        );
        AppError { message: words, code: ErrorCode::BadRequest, ..error }
    })
}

fn try_to_write(folder: &Path) -> Result<()> {
    let ours = Path::new(SECOND_BACKUPS);
    refuse_links(folder, &ours.join("write-test.tmp"))?;
    let ours = folder.join(ours);
    fs::create_dir_all(&ours)?;
    let test = ours.join("write-test.tmp");
    fs::write(&test, "Made by the app to see whether it can write here.")?;
    Ok(fs::remove_file(&test)?)
}
