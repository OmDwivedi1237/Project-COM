use engine::core::errors::{AppError, ErrorCode};
use engine::core::platform::Platform;
use tauri::AppHandle;
use tauri_plugin_opener::{open_path, open_url};

pub fn make_platform(app: &AppHandle) -> Platform {
    let (assets, restarting) = (app.clone(), app.clone());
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
        // 01a Task 11 brings the entry that starts the app with Windows. Until then there is none.
        set_autostart: Box::new(|_| {
            Err(AppError::new(
                ErrorCode::Internal,
                "This version can't start with Windows yet. Open the app yourself after signing in.",
            ))
        }),
        is_autostart_on: Box::new(|| Ok(false)),
    }
}
