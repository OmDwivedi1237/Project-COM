use tauri::AppHandle;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;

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

pub fn run_item(app: &AppHandle, item: &str) {
    match item {
        OPEN => open_window(app),
        QUIT => app.exit(0),
        _ => {}
    }
}
