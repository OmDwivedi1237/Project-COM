use std::path::PathBuf;

use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::access_guard::{PhoneLogin, is_tailnet_name};
use super::errors::{AppError, ErrorCode, Result};
use super::owner_db::{Json, OwnerDb};
use crate::backup::second_folder::is_on_drive;

pub struct Setting<T> {
    pub key: &'static str,
    /// Until the student saves another value.
    pub fallback: fn() -> T,
    pub is_ok: fn(&T) -> bool,
}

// The one list. Each section adds its own here.
pub const SYNC_MINUTES: Setting<u32> = Setting {
    key: "sync_minutes",
    fallback: || 60,
    is_ok: |minutes| *minutes >= 15,
};

/// Only the installed app does it, see `autostart.rs`.
pub const START_WITH_WINDOWS: Setting<bool> = Setting {
    key: "start_with_windows",
    fallback: || true,
    is_ok: |_| true,
};

/// Whether the phone listener runs.
pub const PHONE_ACCESS: Setting<bool> = Setting {
    key: "phone_access",
    fallback: || false,
    is_ok: |_| true,
};
/// The one login that gets in, and the address that it uses.
pub const APPROVED_PHONE: Setting<Option<PhoneLogin>> = Setting {
    key: "approved_phone",
    fallback: || None,
    is_ok: |phone| {
        phone
            .as_ref()
            .is_none_or(|phone| is_tailnet_name(&phone.host))
    },
};

/// The last good backup in the data folder.
pub const LAST_BACKUP_AT: Setting<Option<Timestamp>> = Setting {
    key: "last_backup_at",
    fallback: || None,
    is_ok: |_| true,
};
/// Where the student wants the backups once more.
pub const SECOND_BACKUP: Setting<Option<SecondBackup>> = Setting {
    key: "second_backup",
    fallback: || None,
    // The value can come from a restored backup. A path into the network would send the login of Windows there.
    is_ok: |second| {
        second
            .as_ref()
            .is_none_or(|second| is_on_drive(&second.folder))
    },
};
/// When a backup was put back. What was told before that isn't told again (05a).
pub const RESTORED_AT: Setting<Option<Timestamp>> = Setting {
    key: "restored_at",
    fallback: || None,
    is_ok: |_| true,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondBackup {
    pub folder: PathBuf,
    /// The moment of the newest backup that is there.
    pub last_good_at: Option<Timestamp>,
}

/// A stored value that no longer fits, for example after an update, gives the fallback.
pub fn read_setting<T: DeserializeOwned>(db: &OwnerDb, setting: &Setting<T>) -> Result<T> {
    let sql = "SELECT value FROM setting WHERE owner_id = :owner_id AND key = :key";
    let Some(stored) = db.get::<String>(sql, json!({ "key": setting.key }))? else {
        return Ok((setting.fallback)());
    };
    match serde_json::from_str(&stored).ok().filter(setting.is_ok) {
        Some(value) => Ok(value),
        None => {
            tracing::warn!(setting = setting.key, "a stored setting no longer fits");
            Ok((setting.fallback)())
        }
    }
}

pub fn save_setting<T: Serialize>(db: &OwnerDb, setting: &Setting<T>, value: &T) -> Result<()> {
    if !(setting.is_ok)(value) {
        let mut error = AppError::new(
            ErrorCode::BadRequest,
            "This value isn't possible here. Choose another one.",
        );
        error.context.push(("setting", setting.key.to_owned()));
        return Err(error);
    }
    db.run(
        "INSERT INTO setting (owner_id, key, value) VALUES (:owner_id, :key, :value)
         ON CONFLICT (owner_id, key) DO UPDATE SET value = excluded.value",
        json!({ "key": setting.key, "value": Json(value) }),
    )
    .map(drop)
}
