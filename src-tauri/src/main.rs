#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod autostart;
mod platform;
mod secret_store;
mod stop;
mod tray;
mod window;

use engine::app::Engine;
use engine::core::caller::Caller;
use engine::core::config::read_config;
use tauri::{App, AppHandle, Manager, RunEvent};

use crate::platform::make_platform;
use crate::secret_store::make_store;
use crate::stop::stop_with_message;

const HIDDEN: &str = "--hidden";

fn main() {
    let context = tauri::generate_context!();
    let product_name = context.package_info().name.clone();
    let app = tauri::Builder::default()
        // First, so that a second start ends before it touches anything.
        .plugin(tauri_plugin_single_instance::init(|app, args, _folder| {
            start_again(app, &args)
        }))
        .invoke_handler(tauri::generate_handler![api::api])
        .setup(|app| {
            // Tauri turns an error of this function into a panic, which nobody would see.
            if let Err(reason) = start(app) {
                stop_with_message(&app.package_info().name, &reason);
            }
            Ok(())
        })
        .build(context);
    match app {
        Ok(app) => app.run(go_on_without_window),
        Err(error) => stop_with_message(&product_name, &error.to_string()),
    }
}

/// The error is the text for the student.
fn start(app: &App) -> Result<(), String> {
    let is_development = app.config().identifier.ends_with(".dev");
    let store = make_store(&app.config().identifier)
        .map_err(|error| format!("Windows didn't open its store for passwords: {error}"))?;
    keyring_core::set_default_store(store);
    let engine = Engine::start(read_config(is_development), make_platform(app.handle()))?;
    app.manage(engine.router(Caller::Window));
    app.manage(api::SeenIds::default());
    app.manage(engine.clone());
    let has_restarted_itself = engine.has_restarted_itself();
    let installed = engine.clone();
    tauri::async_runtime::spawn(async move { installed.keep_autostart().await });
    let phone = engine.clone();
    tauri::async_runtime::spawn(async move { phone.start_phone_access().await });
    tauri::async_runtime::spawn(engine.run_jobs());
    tray::add_tray(app.handle())
        .map_err(|error| format!("Windows didn't show its icon in the tray: {error}"))?;
    if has_restarted_itself || !std::env::args().any(|arg| arg == HIDDEN) {
        window::open_window(app.handle());
    }
    Ok(())
}

fn go_on_without_window(_app: &AppHandle, event: RunEvent) {
    // Without a code it was only the last window that closed. [Quit] gives a code.
    if let RunEvent::ExitRequested {
        code: None, api, ..
    } = event
    {
        api.prevent_exit();
    }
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
