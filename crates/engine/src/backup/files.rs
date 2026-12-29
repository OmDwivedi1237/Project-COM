//! Files and folders as backups need them: checked, whole or not there at all, and never through a link.
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use jiff::Timestamp;
use sha2::{Digest, Sha256};

use crate::core::errors::{AppError, ErrorCode, Result};

/// A virus scanner may hold a file for a moment. Who works on many files waits this long for all of them together.
pub const LONGEST_WAIT: Duration = Duration::from_secs(10);
const PAUSE: Duration = Duration::from_millis(100);

/// What isn't finished. Never read, and deleted by the next one that works in the same folder.
const PARTIAL: &str = ".partial-";
/// Written last. A folder without it is not ours.
pub const MANIFEST: &str = "manifest.json";

pub fn is_there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// Junctions too. What isn't there is no link.
pub fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|data| data.is_symlink())
}

/// Every part of `inside` below `base`. Where `base` itself is, was the student's choice.
pub fn refuse_links(base: &Path, inside: &Path) -> Result<()> {
    let mut path = base.to_owned();
    for part in inside {
        path.push(part);
        if is_link(&path) {
            let words = format!(
                "{} is a link to another place, and the app doesn't follow it. Remove the link, then try again.",
                path.display()
            );
            return Err(AppError::new(ErrorCode::Internal, &words));
        }
    }
    Ok(())
}

/// Copies what can be read, and gives back the hash of it. `None`: the source can't be read to its end, also not after
/// a while if another program holds it. An error is about the target.
fn read_through(
    source: &Path,
    target: &mut impl Write,
    wait: &mut Duration,
) -> io::Result<Option<String>> {
    let give_up = |error: io::Error| {
        tracing::warn!(cause = %error, "a file could not be read");
        Ok(None)
    };
    let mut file = match try_for_a_while(wait, is_held, || File::open(source)) {
        Ok(file) => file,
        Err(error) => return give_up(error),
    };
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        match try_for_a_while(wait, is_held, || file.read(&mut buffer)) {
            Ok(0) => break,
            Ok(count) => {
                hasher.update(&buffer[..count]);
                target.write_all(&buffer[..count])?;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return give_up(error),
        }
    }
    let hash = hasher.finalize();
    Ok(Some(
        hash.iter().map(|byte| format!("{byte:02x}")).collect(),
    ))
}

pub fn hash_file(file: &Path) -> Result<String> {
    let mut wait = LONGEST_WAIT;
    read_through(file, &mut io::sink(), &mut wait)?
        .ok_or_else(|| AppError::internal("a file that was just written can't be read"))
}

pub fn is_intact(base: &Path, inside: &Path, sha256: &str, wait: &mut Duration) -> Result<bool> {
    refuse_links(base, inside)?;
    let hash = read_through(&base.join(inside), &mut io::sink(), wait)?;
    Ok(hash.as_deref() == Some(sha256))
}

/// `false`: the source isn't there or isn't what it should be, and the target was left alone.
/// The target is there only when it is whole.
pub fn copy_checked(
    (from_base, from): (&Path, &Path),
    (to_base, to): (&Path, &Path),
    sha256: &str,
    wait: &mut Duration,
) -> Result<bool> {
    let partial = to.with_extension("partial");
    refuse_links(from_base, from)?;
    refuse_links(to_base, &partial)?;
    let partial = to_base.join(partial);
    if let Some(folder) = partial.parent() {
        fs::create_dir_all(folder)?;
    }
    let copied = File::create(&partial).and_then(|mut file| {
        let hash = read_through(&from_base.join(from), &mut file, wait)?;
        file.sync_all()?;
        Ok(hash)
    });
    if matches!(&copied, Ok(hash) if hash.as_deref() == Some(sha256)) {
        rename_within(wait, &partial, &to_base.join(to))?;
        return Ok(true);
    }
    // Also on a full disk, where it would only be in the way. The error to tell is the one of the copy.
    let removed = fs::remove_file(&partial);
    copied?;
    removed?;
    Ok(false)
}

/// Whole or not at all, also when the power goes off.
pub fn write_whole(file: &Path, text: &[u8]) -> Result<()> {
    let partial = file.with_extension("partial");
    let mut open = File::create(&partial)?;
    open.write_all(text)?;
    open.sync_all()?;
    drop(open);
    rename(&partial, file)
}

pub fn rename(from: &Path, to: &Path) -> Result<()> {
    rename_within(&mut { LONGEST_WAIT }, from, to)
}

fn rename_within(wait: &mut Duration, from: &Path, to: &Path) -> Result<()> {
    try_for_a_while(wait, can_pass, || fs::rename(from, to))
        .map_err(|error| explain_held(from, error))
}

/// With everything in it. Of a link only the link itself.
pub fn remove(path: &Path) -> Result<()> {
    try_for_a_while(&mut { LONGEST_WAIT }, can_pass, || remove_at_once(path))
        .map_err(|error| explain_held(path, error))
}

/// For what is in nobody's way. A later start tries it again.
pub fn try_to_remove(path: &Path) {
    if let Err(error) = remove_at_once(path) {
        tracing::warn!(cause = %error, "a folder that isn't needed any more was not deleted");
    }
}

fn remove_at_once(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(data) if data.is_symlink() => fs::remove_dir(path).or_else(|_| fs::remove_file(path)),
        Ok(data) if data.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
    }
}

/// `wait` is how long it may still take, and less after it.
fn try_for_a_while<T>(
    wait: &mut Duration,
    is_worth_it: fn(&io::Error) -> bool,
    mut work: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    loop {
        let started = Instant::now();
        match work() {
            Err(error) if is_worth_it(&error) && !wait.is_zero() => {
                std::thread::sleep(PAUSE);
                *wait = wait.saturating_sub(started.elapsed());
            }
            result => return result,
        }
    }
}

/// For renaming and deleting. A folder with an open file in it is refused with the same number as missing rights.
fn can_pass(error: &io::Error) -> bool {
    !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::StorageFull)
}

/// Another program has the file open, or a part of it.
fn is_held(error: &io::Error) -> bool {
    const SHARING_VIOLATION: i32 = 32;
    const LOCK_VIOLATION: i32 = 33;
    matches!(
        error.raw_os_error(),
        Some(SHARING_VIOLATION | LOCK_VIOLATION)
    )
}

/// Another program has the file open, or it may not be changed: Windows says the same for both.
pub fn is_refused(error: &AppError) -> bool {
    let source = error.source.as_ref();
    source
        .and_then(|source| source.downcast_ref::<io::Error>())
        .is_some_and(|error| is_held(error) || error.kind() == ErrorKind::PermissionDenied)
}

/// Why something couldn't be renamed or deleted, and what helps.
pub fn explain_held(path: &Path, error: io::Error) -> AppError {
    let path = path.display();
    let message = if is_held(&error) {
        format!(
            "Another program is using {path}. Close every program that shows this folder, also File Explorer, then try again."
        )
    } else {
        match error.kind() {
            ErrorKind::StorageFull => {
                format!("The disk with {path} is full. Free some space, then try again.")
            }
            ErrorKind::PermissionDenied => format!(
                "The app can't change {path}. Perhaps another program is using it, also File Explorer: close it, then try again. If that doesn't help, you may not write there: check the rights of this folder."
            ),
            _ => format!(
                "The app can't change {path}. Check that its drive is connected and works, then try again."
            ),
        }
    };
    AppError {
        message,
        ..AppError::internal(error)
    }
}

/// A folder in `root` that nobody sees until it is whole. Its name is the moment then. A stop leaves the partial one,
/// and the next call deletes it.
pub fn build_folder<T>(
    base: &Path,
    root: &str,
    now: Timestamp,
    work: impl FnOnce(&Path) -> Result<T>,
) -> Result<(PathBuf, T)> {
    refuse_links(base, Path::new(root))?;
    let root = base.join(root);
    fs::create_dir_all(&root)?;
    remove_partials(&root)?;
    let stamp = make_stamp(now);
    let partial = root.join(format!("{PARTIAL}{stamp}"));
    fs::create_dir(&partial)?;
    let made = work(&partial).and_then(|made| {
        let folder = find_free_name(&root, &stamp)?;
        rename(&partial, &folder)?;
        Ok((folder, made))
    });
    if made.is_err()
        && let Err(error) = remove(&partial)
    {
        tracing::warn!(
            cause = error.describe_cause(),
            "a partial folder was not deleted"
        );
    }
    made
}

pub fn remove_partials(root: &Path) -> Result<()> {
    for (name, path) in list_folders(root)? {
        if name.strip_prefix(PARTIAL).is_some_and(is_stamp) {
            remove(&path)?;
        }
    }
    Ok(())
}

/// `name`, or with a number after it if there is one already.
pub fn find_free_name(root: &Path, name: &str) -> Result<PathBuf> {
    let numbered = (2..).map(|number| format!("{name}-{number}"));
    std::iter::once(name.to_owned())
        .chain(numbered)
        .map(|name| root.join(name))
        .find(|path| !is_there(path))
        .ok_or_else(|| AppError::internal("no name is free"))
}

/// The finished ones in `root`, which have a moment as their name.
pub fn list_finished(root: &Path) -> Result<Vec<PathBuf>> {
    let folders = list_folders(root)?.into_iter();
    let finished = folders.filter(|(name, _)| is_stamp(name));
    Ok(finished.map(|(_, path)| path).collect())
}

/// Of those, the ones that say what they are. Others may be the student's.
pub fn list_with_manifest(root: &Path) -> Result<Vec<PathBuf>> {
    let mut folders = list_finished(root)?;
    folders.retain(|folder| folder.join(MANIFEST).is_file());
    Ok(folders)
}

/// In two steps, so that a folder that is only half deleted no longer looks finished.
pub fn remove_finished(folder: &Path) -> Result<()> {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let partial = folder.with_file_name(format!("{PARTIAL}{name}"));
    remove(&partial)?;
    rename(folder, &partial)?;
    remove(&partial)
}

/// Real folders only, by name. None if `root` isn't there or is a link.
pub fn list_folders(root: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut folders = Vec::new();
    if is_link(root) || !root.is_dir() {
        return Ok(folders);
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir()
            && let Ok(name) = entry.file_name().into_string()
        {
            folders.push((name, entry.path()));
        }
    }
    folders.sort();
    Ok(folders)
}

/// `2026-10-06T12-00-00Z`, because a name can't have a colon.
pub fn make_stamp(now: Timestamp) -> String {
    now.to_string().replace(':', "-")
}

pub fn is_stamp(name: &str) -> bool {
    let Some((date, time)) = name.split_once('T') else {
        return false;
    };
    let Some((time, number)) = time.split_once('Z') else {
        return false;
    };
    let is_number = |text: &str| text.parse::<u32>().is_ok();
    let moment = format!("{date}T{}Z", time.replace('-', ":"));
    moment.parse::<Timestamp>().is_ok()
        && (number.is_empty() || number.strip_prefix('-').is_some_and(is_number))
}
