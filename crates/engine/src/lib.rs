//! Everything the app does without a window: database, routes and jobs.
pub mod app;
pub mod core {
    pub mod config;
    pub mod database;
    pub mod errors;
    pub mod jobs;
    pub mod routes;
    #[cfg(feature = "test-routes")]
    mod test_routes;
}
