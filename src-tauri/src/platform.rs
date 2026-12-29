use std::path::Path;

use engine::core::errors::{AppError, Result};
use engine::core::platform::Platform;
use tauri::AppHandle;
use tauri_plugin_opener::{open_path, open_url};

use crate::autostart::{is_autostart_on, set_autostart};

pub fn make_platform(app: &AppHandle) -> Platform {
    let (assets, restarting) = (app.clone(), app.clone());
    let name = app.package_info().name.clone();
    let same_name = name.clone();
    Platform {
        read_asset: Box::new(move |path| {
            let files = assets.asset_resolver();
            // `get` gives the page for every file that isn't there.
            let is_there = files
                .iter()
                .any(|(name, _)| name.trim_start_matches('/') == path);
            is_there
                .then(|| files.get(path.to_owned()))?
                .map(|file| file.bytes)
        }),
        open_url: Box::new(|url| open_url(url, None::<&str>).map_err(AppError::internal)),
        open_folder: Box::new(|folder| open_path(folder, None::<&str>).map_err(AppError::internal)),
        mark_from_internet: Box::new(mark_from_internet),
        restart: Box::new(move || restarting.request_restart()),
        set_autostart: Box::new(move |is_on| set_autostart(&name, is_on)),
        is_autostart_on: Box::new(move || is_autostart_on(&same_name)),
    }
}

/// What a browser does with a download: a second stream beside the content. It says "internet", and not from where.
fn mark_from_internet(file: &Path) -> Result<()> {
    let mut stream = file.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    Ok(std::fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marked_file_keeps_its_content_and_its_mark_also_under_another_name() {
        let folder = std::env::temp_dir().join(format!("study-app-mark-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (file, renamed) = (folder.join("a.partial"), folder.join("Übung (2).pdf"));
        std::fs::write(&file, "content").unwrap();
        mark_from_internet(&file).unwrap();
        std::fs::rename(&file, &renamed).unwrap();
        assert_eq!(std::fs::read_to_string(&renamed).unwrap(), "content");
        let stream = format!("{}:Zone.Identifier", renamed.display());
        let mark = std::fs::read_to_string(stream).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(mark, "[ZoneTransfer]\r\nZoneId=3\r\n");
    }
}
