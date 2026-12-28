use std::error::Error;

use tauri_build::{AppManifest, Attributes};

fn main() -> Result<(), Box<dyn Error>> {
    // Tauri refuses to compile without this folder. Vite fills it.
    std::fs::create_dir_all("../dist")?;
    println!("cargo:rerun-if-changed=../dist");

    if std::env::var("PROFILE").is_ok_and(|profile| profile == "debug") {
        use_development_config()?;
    }
    let commands = AppManifest::new().commands(&["api"]);
    tauri_build::try_build(Attributes::new().app_manifest(commands))?;
    Ok(())
}

/// Every debug build is the development app, however it was started.
/// With the identifier of the installed app it would open the real data.
#[allow(unsafe_code)]
fn use_development_config() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=tauri.dev.conf.json");
    let config = std::fs::read_to_string("tauri.dev.conf.json")
        .map_err(|error| format!("tauri.dev.conf.json: {error}"))?;
    let config = config.lines().collect::<String>();
    println!("cargo:rustc-env=TAURI_CONFIG={config}");
    // SAFETY: this build script has one thread, so nothing reads the environment at the same time.
    unsafe { std::env::set_var("TAURI_CONFIG", config) };
    Ok(())
}
