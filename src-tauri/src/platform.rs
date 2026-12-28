use engine::core::errors::AppError;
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
        restart: Box::new(move || restarting.request_restart()),
        set_autostart: Box::new(move |is_on| set_autostart(&name, is_on)),
        is_autostart_on: Box::new(move || is_autostart_on(&same_name)),
    }
}
