use std::ffi::OsString;
use std::path::{Path, PathBuf, absolute};

use super::errors::{AppError, ErrorCode, Result};

/// Set by OneDrive to where its folders really are, whatever they are called.
const ONEDRIVE_VARIABLES: [&str; 3] = ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"];

/// What the environment decides. Everything the student can change is a setting.
#[derive(Debug)]
pub struct Config {
    /// The data folder. A development build has one of its own.
    pub home: PathBuf,
    /// Where the phone listener answers.
    pub port: u16,
    /// Put on the PC by the installer, and no data folder of its own by `STUDY_HOME`. Only this one starts with Windows.
    pub is_installed: bool,
}

pub fn read_config(is_development: bool) -> Result<Config> {
    let mut config = check_config(|name| std::env::var_os(name), is_development)?;
    // The installer puts it beside the program. A release build that was only built has none.
    let uninstaller = std::env::current_exe()?.with_file_name("uninstall.exe");
    config.is_installed &= uninstaller.is_file();
    Ok(config)
}

pub fn check_config(
    read: impl Fn(&str) -> Option<OsString>,
    is_development: bool,
) -> Result<Config> {
    let (folder, port) = if is_development {
        ("study-app-data-dev", 8788)
    } else {
        ("study-app-data", 8787)
    };
    let own_home = read("STUDY_HOME");
    let is_installed = !is_development && own_home.is_none();
    let home = match own_home {
        Some(home) => check_home(Path::new(&home), &read)?,
        None => read("LOCALAPPDATA")
            .map(|parent| Path::new(&parent).join(folder))
            .ok_or_else(|| refuse("Windows gave no folder for the data of apps."))?,
    };
    let port = match read("STUDY_PORT") {
        Some(port) => check_port(&port.to_string_lossy())?,
        None => port,
    };
    Ok(Config {
        home,
        port,
        is_installed,
    })
}

fn refuse(message: &str) -> AppError {
    AppError::new(ErrorCode::Internal, message)
}

fn check_port(port: &str) -> Result<u16> {
    port.parse()
        .ok()
        .filter(|port| *port > 0)
        .ok_or_else(|| refuse("STUDY_PORT must be a number from 1 to 65535."))
}

fn check_home(home: &Path, read: &impl Fn(&str) -> Option<OsString>) -> Result<PathBuf> {
    if !home.is_absolute() {
        return Err(refuse(
            "STUDY_HOME must be a full path, like C:\\study-data.",
        ));
    }
    // Resolves `..`, which could hide a folder from the checks below.
    let home = absolute(home)?;
    if home.ancestors().any(|folder| folder.join(".git").exists()) {
        return Err(refuse(
            "STUDY_HOME is inside a Git repository, where private data could be published. Choose another folder.",
        ));
    }
    if is_in_cloud_drive(&home, read) {
        return Err(refuse(
            "STUDY_HOME is inside a folder of OneDrive, Dropbox or Google Drive. They can break the open database. Choose another folder.",
        ));
    }
    Ok(home)
}

// shortcut: knows the English names that these programs give their folders, add others when a student has one
fn is_in_cloud_drive(home: &Path, read: &impl Fn(&str) -> Option<OsString>) -> bool {
    // Windows doesn't tell upper case from lower case.
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    let home = lower(home);
    let has_known_name = home.iter().any(|name| {
        let name = name.to_string_lossy();
        name.starts_with("onedrive")
            || name.starts_with("dropbox")
            || name.ends_with(" dropbox")
            || name.starts_with("google drive")
            || name == "my drive"
            || name.starts_with("my drive (")
            || name == "shared drives"
    });
    has_known_name
        || ONEDRIVE_VARIABLES
            .iter()
            .filter_map(|name| read(name))
            .filter(|folder| !folder.is_empty())
            .any(|folder| home.starts_with(lower(Path::new(&folder))))
}
