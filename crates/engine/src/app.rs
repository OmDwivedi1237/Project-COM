use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use jiff::Timestamp;
use tower::ServiceExt;

use crate::core::config::Config;
use crate::core::database::Database;
use crate::core::errors::{Result, explain_start_failure};
use crate::core::log::{save_start_error, start_log};
use crate::core::routes::build_router;

type Clock = Arc<dyn Fn() -> Timestamp + Send + Sync>;

#[derive(Clone)]
pub struct Engine {
    pub(crate) database: Database,
    clock: Clock,
}

impl Engine {
    /// The log first, then the data. The error is the text for the message box.
    pub fn start(config: Result<Config>) -> std::result::Result<Self, String> {
        // A folder that was refused gets no file either.
        let home = config.map_err(|error| error.message)?.home;
        start_log(&home)
            .and_then(|()| Self::open(&home, Timestamp::now))
            .map_err(|error| {
                let reason = explain_start_failure(&error, &home);
                match save_start_error(&home, &error) {
                    Ok(file) => format!("{reason}\n\nDetails: {}", file.display()),
                    Err(_) => reason,
                }
            })
    }

    /// Opens the database in the data folder, and makes both if they aren't there.
    pub fn open(
        home: &Path,
        clock: impl Fn() -> Timestamp + Send + Sync + 'static,
    ) -> Result<Self> {
        let data = home.join("data");
        std::fs::create_dir_all(&data)?;
        Ok(Self {
            database: Database::open(&data.join("app.db"), clock())?,
            clock: Arc::new(clock),
        })
    }

    /// The only clock of the engine. Tests move it.
    pub fn now(&self) -> Timestamp {
        (self.clock)()
    }

    pub fn router(&self) -> Router {
        build_router(self.clone())
    }
}

/// Calls a route directly, without a port.
pub async fn answer(router: Router, request: Request) -> Response {
    let Ok(response) = router.oneshot(request).await;
    response
}
