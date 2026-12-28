use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use super::access_guard::{PhoneLogin, is_tailnet_name};
use super::errors::{AppError, ErrorCode, Result};
use super::owner_db::{Json, OwnerDb};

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
