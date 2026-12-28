use engine::app::Engine;
use engine::core::caller::Caller;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::window::open_window;

const OPEN: &str = "open";
const SYNC: &str = "sync";
const STATE: &str = "state";
const QUIT: &str = "quit";

pub fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN, "Open", true, None::<&str>)?;
    let sync = MenuItem::with_id(app, SYNC, "Sync now", true, None::<&str>)?;
    // Only to read, so it can't be chosen.
    let state = MenuItem::with_id(app, STATE, "", false, None::<&str>)?;
    let line = PredefinedMenuItem::separator(app)?;
    let quit_text = "Quit (no syncs and no reminders until you open it again)";
    let quit = MenuItem::with_id(app, QUIT, quit_text, true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip(&app.package_info().name)
        .menu(&Menu::with_items(
            app,
            &[&open, &sync, &state, &line, &quit],
        )?)
        .on_menu_event(|app, event| run_item(app, event.id().as_ref()));
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    show_state(app.state::<Engine>().inner().clone(), state);
    Ok(())
}

/// The same words as on the page. A menu that is open changes too.
fn show_state(engine: Engine, item: MenuItem<Wry>) {
    tauri::async_runtime::spawn(async move {
        let owner = engine.owner_of(&Caller::Window);
        let show = |words: String| {
            // In a menu, "&" underlines the next letter.
            if let Err(error) = item.set_text(words.replace('&', "&&")) {
                tracing::warn!(cause = %error, "the tray doesn't show the state of Canvas");
            }
        };
        engine.tell_canvas_state(&owner, show).await;
    });
}

/// How it goes stands in the menu and on the page.
fn sync(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let engine = app.state::<Engine>();
        let owner = engine.owner_of(&Caller::Window);
        if let Err(error) = engine.sync_now(&owner).await {
            tracing::warn!(code = ?error.code, "no sync was started from the tray");
            // The page says why, or connects Canvas.
            open_window(&app);
        }
    });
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
        SYNC => sync(app.clone()),
        QUIT => quit(app.clone()),
        _ => {}
    }
}
