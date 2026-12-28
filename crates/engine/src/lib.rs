//! Everything the app does without a window: database, routes and jobs.
pub mod app;
pub mod backup {
    #[allow(clippy::module_inception)]
    pub mod backup;
    pub(crate) mod delete_all;
    mod export;
    pub mod files;
    pub mod job;
    pub mod pending;
    mod restore;
    pub mod routes;
    mod schema;
    pub(crate) mod second_folder;
    pub mod stops;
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
    pub mod registry;
    pub mod routes;
    pub mod secret;
    pub mod secret_store;
    pub mod settings;
    #[cfg(feature = "test-routes")]
    pub(crate) mod test_routes;
}
