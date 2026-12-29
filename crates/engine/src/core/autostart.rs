//! Starting with Windows. What it does there is a function of the platform, so tests and development builds
//! never touch it.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::caller::Caller;
use super::errors::{AppError, ErrorCode, Result};
use super::settings::{START_WITH_WINDOWS, read_setting, save_setting};
use crate::app::Engine;

/// What Settings says about this PC.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PcSettings {
    /// As it is, not as it was asked for: the Task Manager can turn it off too.
    starts_with_windows: bool,
    data_folder: String,
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct AutostartSwitch {
    pub is_on: bool,
}

impl Engine {
    /// At each start: a newer version that was installed by hand has removed the entry.
    pub async fn keep_autostart(&self) {
        if !self.is_installed {
            return;
        }
        let owner = self.owner_of(&Caller::Window);
        let write = self.with_db(&owner, |db| {
            if read_setting(db, &START_WITH_WINDOWS)? {
                (db.services().platform.set_autostart)(true)?;
            }
            Ok(())
        });
        if let Err(error) = write.await {
            let cause = error.describe_cause();
            tracing::error!(cause, "the entry to start with Windows was not written");
        }
    }

    pub async fn switch_autostart(&self, is_on: bool) -> Result<()> {
        if !self.is_installed {
            return Err(AppError::new(
                ErrorCode::Conflict,
                "Only the installed app can start with Windows, and this copy isn't installed.",
            ));
        }
        let owner = self.owner_of(&Caller::Window);
        self.with_db(&owner, move |db| {
            (db.services().platform.set_autostart)(is_on)?;
            save_setting(db, &START_WITH_WINDOWS, &is_on)
        })
        .await?;
        if is_on && !(self.services.platform.is_autostart_on)() {
            return Err(AppError::new(
                ErrorCode::Conflict,
                "Windows keeps this app off. Open the Task Manager, choose Startup apps, and enable Project COM there.",
            ));
        }
        Ok(())
    }

    pub(super) fn read_pc_settings(&self) -> PcSettings {
        PcSettings {
            starts_with_windows: self.is_installed && (self.services.platform.is_autostart_on)(),
            data_folder: self.home.display().to_string(),
        }
    }
}
