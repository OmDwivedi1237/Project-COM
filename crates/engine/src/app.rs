use std::path::Path;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use tower::ServiceExt;

use crate::core::database::Database;
use crate::core::errors::Result;
use crate::core::routes::build_router;

#[derive(Clone)]
pub struct Engine {
    pub(crate) database: Database,
}

impl Engine {
    /// Opens the database in the data folder, and makes both if they aren't there.
    pub fn open(home: &Path) -> Result<Self> {
        let data = home.join("data");
        std::fs::create_dir_all(&data)?;
        Ok(Self {
            database: Database::open(&data.join("app.db"))?,
        })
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
