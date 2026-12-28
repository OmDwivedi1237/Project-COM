//! Tests of the engine, in the same folders as crates/engine/src.
mod backup {
    #[allow(clippy::module_inception)] // the file has the name of the one it tests
    mod backup;
    mod export;
    mod held_files;
    mod refused_backups;
    pub mod restore;
    mod this_pc;
}
mod canvas {
    mod address;
    mod client;
    mod connect;
    mod connection_status;
    mod courses;
    mod fake_canvas;
    mod files;
    mod followed_courses;
    mod hidden_lists;
    mod logins;
    mod no_readable_token;
    mod proof;
    mod read_courses;
    mod read_records;
    mod refusals;
    mod replace_token;
    mod sync;
    mod sync_stops;
}
mod core {
    mod access_guard;
    mod activity;
    mod autostart;
    mod config;
    mod database;
    mod errors;
    pub mod http;
    mod jobs;
    pub mod log;
    mod owner_db;
    mod phone_listener;
    mod platform;
    mod public_address;
    mod public_fetch;
    mod routes;
    mod secret_store;
    mod settings;
}
mod sources {
    mod import_records;
}
