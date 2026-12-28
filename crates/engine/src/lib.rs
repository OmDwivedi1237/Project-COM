//! Everything the app does without a window: database, routes and jobs.
pub mod app;
pub mod core {
    pub mod caller;
    pub mod config;
    pub mod database;
    pub mod errors;
    pub mod jobs;
    pub mod log;
    pub mod routes;
    pub mod secret;
    #[cfg(feature = "test-routes")]
    mod test_routes;
}
