//! Everything the app does without a window: database, routes and jobs.
pub mod app;
pub mod backup {
    #[allow(clippy::module_inception)]
    pub mod backup;
    pub(crate) mod delete_all;
    pub(crate) mod export;
    pub mod files;
    pub mod job;
    pub mod pending;
    mod restore;
    pub mod routes;
    mod schema;
    pub(crate) mod second_folder;
    pub mod stops;
}
pub mod canvas {
    pub mod address;
    pub mod canvas_source;
    pub mod client;
    pub mod connect;
    pub mod courses;
    mod endpoints;
    pub mod files;
    mod followed_courses;
    pub mod login;
    pub mod map_records;
    pub(crate) mod routes;
    pub mod status;
    pub mod sync;
    mod sync_store;
    pub mod token_login;
}
pub mod core {
    pub mod access_guard;
    pub mod activity;
    pub mod autostart;
    pub mod caller;
    pub mod config;
    pub mod database;
    pub mod errors;
    pub mod file_store;
    pub mod http;
    pub mod jobs;
    pub mod log;
    pub mod owner_db;
    pub mod phone_listener;
    pub mod platform;
    pub mod public_address;
    pub mod public_fetch;
    pub mod registry;
    pub mod routes;
    pub mod secret;
    pub mod secret_store;
    pub mod settings;
    #[cfg(feature = "test-routes")]
    pub(crate) mod test_routes;
}
pub mod sources {
    pub mod import_records;
}
