//! Tests of the engine, in the same folders as crates/engine/src.
mod backup {
    #[allow(clippy::module_inception)] // the file has the name of the one it tests
    mod backup;
    mod export;
    mod held_files;
    mod refused_backups;
    mod restore;
    mod this_pc;
}
mod core {
    mod access_guard;
    mod activity;
    mod autostart;
    mod config;
    mod database;
    mod errors;
    mod http;
    mod jobs;
    mod log;
    mod owner_db;
    mod phone_listener;
    mod platform;
    mod routes;
    mod secret_store;
    mod settings;
}
