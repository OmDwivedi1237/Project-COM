use tauri_build::{AppManifest, Attributes};

fn main() {
    // Tauri refuses to compile without this folder. Vite fills it.
    std::fs::create_dir_all("../dist").expect("the folder dist can be made");
    println!("cargo:rerun-if-changed=../dist");

    if std::env::var("PROFILE").is_ok_and(|profile| profile == "debug") {
        use_development_config();
    }
    let commands = AppManifest::new().commands(&["api"]);
    tauri_build::try_build(Attributes::new().app_manifest(commands))
        .expect("Tauri's build step works");
}

/// Every debug build is the development app, however it was started.
/// With the identifier of the installed app it would open the real data.
fn use_development_config() {
    println!("cargo:rerun-if-changed=tauri.dev.conf.json");
    let config =
        std::fs::read_to_string("tauri.dev.conf.json").expect("tauri.dev.conf.json can be read");
    let config = config.lines().collect::<String>();
    println!("cargo:rustc-env=TAURI_CONFIG={config}");
    // SAFETY: a build script has one thread, and nothing has read the environment yet.
    unsafe { std::env::set_var("TAURI_CONFIG", config) };
}
