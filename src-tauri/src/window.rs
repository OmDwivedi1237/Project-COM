use tauri::{AppHandle, Manager, WebviewWindowBuilder};

const LABEL: &str = "main";
const OWN_ADDRESS: &str = "http://tauri.localhost/";

/// The one way to the window: at the start, from the tray and at a second start.
/// As a task, because building a window inside an event handler deadlocks on Windows.
pub fn open_window(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = show_or_build(&app) {
            tracing::error!(cause = %error, "the window did not open");
        }
    });
}

fn show_or_build(app: &AppHandle) -> tauri::Result<()> {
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
