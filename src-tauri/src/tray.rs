use engine::app::Engine;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

use crate::window::open_window;

const OPEN: &str = "open";
const QUIT: &str = "quit";

pub fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN, "Open", true, None::<&str>)?;
    let quit_text = "Quit (no syncs and no reminders until you open it again)";
    let quit = MenuItem::with_id(app, QUIT, quit_text, true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip(&app.package_info().name)
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .on_menu_event(|app, event| run_item(app, event.id().as_ref()));
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// As a task, so that Windows doesn't call the app frozen while it waits.
fn quit(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        app.state::<Engine>().finish_jobs().await;
        app.exit(0);
    });
}

pub fn run_item(app: &AppHandle, item: &str) {
    match item {
        OPEN => open_window(app),
        QUIT => quit(app.clone()),
        _ => {}
    }
}
