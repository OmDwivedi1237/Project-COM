#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod tray;
mod window;

use engine::app::Engine;
use engine::core::config::find_home;
use tauri::{AppHandle, Manager, RunEvent};

const HIDDEN: &str = "--hidden";

fn main() {
    tauri::Builder::default()
        // First, so that a second start ends before it touches anything.
        .plugin(tauri_plugin_single_instance::init(|app, args, _folder| {
            start_again(app, &args)
        }))
        .invoke_handler(tauri::generate_handler![api::api])
        .setup(|app| {
            let is_development = app.config().identifier.ends_with(".dev");
            let engine = Engine::open(&find_home(is_development)?)?;
            app.manage(engine.router());
            tauri::async_runtime::spawn(engine.run_jobs());
            tray::add_tray(app.handle())?;
            if !std::env::args().any(|arg| arg == HIDDEN) {
                window::open_window(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        // Nothing runs yet that could show an error. The words go to the panic message.
        .expect("the app can start")
        .run(|_app, event| {
            // Without a code it was only the last window that closed. [Quit] gives a code.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}

/// The student started the app while it was already running.
fn start_again(app: &AppHandle, args: &[String]) {
    #[cfg(feature = "test-routes")]
    if let Some(item) = args.iter().find_map(|arg| arg.strip_prefix("--test-tray=")) {
        return tray::run_item(app, item);
    }
    if !args.iter().any(|arg| arg == HIDDEN) {
        window::open_window(app);
    }
}
