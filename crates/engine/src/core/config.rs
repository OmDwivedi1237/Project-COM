use std::ffi::OsString;
use std::path::PathBuf;

use super::errors::{AppError, Result};

/// The data folder of this start. A development build has one of its own.
pub fn find_home(is_development: bool) -> Result<PathBuf> {
    choose_home(
        std::env::var_os("STUDY_HOME"),
        std::env::var_os("LOCALAPPDATA"),
        is_development,
    )
}

pub fn choose_home(
    study_home: Option<OsString>,
    local_app_data: Option<OsString>,
    is_development: bool,
) -> Result<PathBuf> {
    if let Some(home) = study_home {
        if home.is_empty() {
            return Err(AppError::internal("STUDY_HOME is set but empty."));
        }
        return Ok(home.into());
    }
    let folder = if is_development {
        "study-app-data-dev"
    } else {
        "study-app-data"
    };
    local_app_data
        .map(|parent| PathBuf::from(parent).join(folder))
        .ok_or_else(|| AppError::internal("Windows gave no folder for the data of apps."))
}
