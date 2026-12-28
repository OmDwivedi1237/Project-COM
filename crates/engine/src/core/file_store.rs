//! Files are kept by their content, below `files`: in the data folder, and once for all backups.
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::errors::{AppError, Result};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StoredFile {
    pub owner_id: String,
    pub sha256: String,
}

impl StoredFile {
    /// `<owner id>\ab\<sha256>`. Both names may come from a backup, so from outside. Only an id and a hash get
    /// through, and neither can be `..`, a drive, a full path or a name that Windows keeps for itself.
    pub fn path(&self) -> Result<PathBuf> {
        let Self { owner_id, sha256 } = self;
        let is_id = Uuid::parse_str(owner_id).is_ok_and(|id| id.to_string() == *owner_id);
        if !is_id || !is_hash(sha256) {
            return Err(AppError::internal("a stored file has an impossible name"));
        }
        Ok([owner_id, &sha256[..2], sha256].iter().collect())
    }
}

/// As the app writes one: 64 small hex digits.
pub fn is_hash(text: &str) -> bool {
    let is_digit = |sign: u8| matches!(sign, b'0'..=b'9' | b'a'..=b'f');
    text.len() == 64 && text.bytes().all(is_digit)
}
