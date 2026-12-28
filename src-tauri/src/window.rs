use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Manager, WebviewWindowBuilder};

use crate::stop::{show_message, stop_with_message};

const LABEL: &str = "main";
const OWN_ADDRESS: &str = "http://tauri.localhost/";

/// Whether there ever was a window, or a message that there can't be one.
static HAS_ANSWERED: AtomicBool = AtomicBool::new(false);

/// One after the other, or a double click on the app's icon asks twice before there is a window, and gets two.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// The one way to the window: at the start, from the tray and at a second start.
/// As a task, because building a window inside an event handler deadlocks on Windows.
pub fn open_window(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = show_or_build(&app);
        let is_first = !HAS_ANSWERED.swap(true, Ordering::Relaxed);
        if let Err(error) = result {
            tracing::error!(cause = %error, "the window did not open");
            let product_name = app.package_info().name.clone();
            if is_first {
                let reason = format!("Windows didn't open its window: {error}");
                stop_with_message(&product_name, &reason);
            }
            let words = "The app still runs, but Windows didn't open its window. Choose Open at its icon beside the clock to try again.";
            let words = format!("{words}\n\n{error}");
            // It waits for the student, and the rest of the app doesn't wait with it.
            tauri::async_runtime::spawn_blocking(move || show_message(&product_name, &words));
        }
    });
}

fn show_or_build(app: &AppHandle) -> tauri::Result<()> {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(window) = app.get_webview_window(LABEL) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    // tauri.conf.json is built into the program and has exactly this one window.
    let config = &app.config().app.windows[0];
    let builder = WebviewWindowBuilder::from_config(app, config)?;
    let builder = builder.on_navigation(|address| address.as_str().starts_with(OWN_ADDRESS));
    builder.title(&app.package_info().name).build()?;
    Ok(())
}
