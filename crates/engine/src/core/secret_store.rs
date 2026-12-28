//! Secrets are in Windows' own store, one entry for each owner and name. The database knows only their names.
use std::collections::HashMap;

use jiff::Timestamp;
use keyring_core::{Entry, Error};
use serde::Deserialize;
use serde_json::json;

use super::errors::{AppError, ErrorCode, Result};
use super::owner_db::OwnerDb;
use super::secret::Secret;

/// More doesn't fit into one entry of Windows.
const LONGEST_SECRET_BYTES: usize = 2560;

/// Should be in the store of this PC, and isn't.
#[derive(Debug, PartialEq, Deserialize)]
pub struct MissingSecret {
    pub name: String,
    /// For the student: "Canvas token".
    pub label: String,
}

/// Also replaces one.
pub fn save_secret(
    db: &OwnerDb,
    name: &str,
    label: &str,
    secret: &Secret,
    now: Timestamp,
) -> Result<()> {
    refuse_in_transaction(db)?;
    let value = secret.reveal().as_bytes();
    if value.len() > LONGEST_SECRET_BYTES {
        return Err(AppError::new(
            ErrorCode::BadRequest,
            "This is too long to be stored. Check that you copied only the part that is asked for.",
        ));
    }
    let entry = find_entry(db, name)?;
    let previous = read_entry(&entry)?;
    entry.set_secret(value).map_err(explain)?;
    let saved = db.run(
        "INSERT INTO secret_name (owner_id, name, label, saved_at) VALUES (:owner_id, :name, :label, :now)
         ON CONFLICT (owner_id, name) DO UPDATE SET label = excluded.label, saved_at = excluded.saved_at",
        json!({ "name": name, "label": label, "now": now }),
    );
    if saved.is_err()
        && let Err(error) = put_back(&entry, previous.as_deref())
    {
        tracing::error!(name, cause = %error, "a secret could not be taken back");
    }
    saved.map(drop)
}

/// After `save_secret`, if what belongs to the new secret could not be saved. Only the store, because the database may be
/// what is broken. So one that was missing before is missing again.
pub fn take_back_secret(db: &OwnerDb, name: &str, previous: Option<&Secret>) -> Result<()> {
    refuse_in_transaction(db)?;
    let previous = previous.map(|previous| previous.reveal().as_bytes());
    put_back(&find_entry(db, name)?, previous).map_err(explain)
}

fn put_back(entry: &Entry, previous: Option<&[u8]>) -> keyring_core::Result<()> {
    match previous {
        Some(previous) => entry.set_secret(previous),
        None => entry.delete_credential(),
    }
}

/// `None` is a normal answer, for example after a restore on another PC: the student enters it again.
pub fn read_secret(db: &OwnerDb, name: &str) -> Result<Option<Secret>> {
    let Some(bytes) = read_entry(&find_entry(db, name)?)? else {
        return Ok(None);
    };
    // The error of `from_utf8` holds the bytes, so it is not passed on.
    let text = String::from_utf8(bytes)
        .map_err(|_| AppError::internal("an entry in the store of Windows is no text"))?;
    Ok(Some(Secret::new(text)))
}

pub fn delete_secret(db: &OwnerDb, name: &str) -> Result<()> {
    refuse_in_transaction(db)?;
    match find_entry(db, name)?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => {}
        Err(error) => return Err(explain(error)),
    }
    let sql = "DELETE FROM secret_name WHERE owner_id = :owner_id AND name = :name";
    db.run(sql, json!({ "name": name })).map(drop)
}

pub fn list_missing_secrets(db: &OwnerDb) -> Result<Vec<MissingSecret>> {
    let sql = "SELECT name, label FROM secret_name WHERE owner_id = :owner_id ORDER BY label, name";
    let mut missing = Vec::new();
    for known in db.all::<MissingSecret>(sql, json!({}))? {
        if read_entry(&find_entry(db, &known.name)?)?.is_none() {
            missing.push(known);
        }
    }
    Ok(missing)
}

/// Every entry of this app, also one that no row names because the app was stopped between the store and the database.
/// `src-tauri` lists only the entries that have the name of the app in front.
pub fn delete_all_secrets() -> Result<()> {
    for entry in Entry::search(&HashMap::new()).map_err(explain)? {
        match entry.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => {}
            Err(error) => return Err(explain(error)),
        }
    }
    Ok(())
}

/// The store of Windows takes no part in a rollback.
fn refuse_in_transaction(db: &OwnerDb) -> Result<()> {
    if db.is_in_transaction() {
        return Err(AppError::internal(
            "a secret can't be changed inside a transaction",
        ));
    }
    Ok(())
}

/// `src-tauri` puts the name of the app in front, so that a development build has entries of its own.
fn find_entry(db: &OwnerDb, name: &str) -> Result<Entry> {
    Entry::new(db.owner().as_str(), name).map_err(explain)
}

fn read_entry(entry: &Entry) -> Result<Option<Vec<u8>>> {
    match entry.get_secret() {
        Ok(value) => Ok(Some(value)),
        Err(Error::NoEntry) => Ok(None),
        Err(error) => Err(explain(error)),
    }
}

/// Only the words of the error. Some kinds also hold the bytes of the entry.
fn explain(error: Error) -> AppError {
    AppError {
        message: "Windows didn't open its store for passwords. Try again.".to_owned(),
        ..AppError::internal(error.to_string())
    }
}
