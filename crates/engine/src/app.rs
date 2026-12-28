use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use jiff::Timestamp;
use rules::ids::Id;
use tower::ServiceExt;

use crate::core::caller::Caller;
use crate::core::config::Config;
use crate::core::database::{Database, MIGRATIONS};
use crate::core::errors::{Result, explain_start_failure};
use crate::core::http::build_router;
use crate::core::jobs::{Job, Jobs};
use crate::core::log::{save_start_error, start_log};
use crate::core::owner_db::Services;
use crate::core::phone_listener::PhoneAccess;
use crate::core::platform::Platform;
use crate::core::registry::Registry;
use crate::core::routes;

type Clock = Box<dyn Fn() -> Timestamp + Send + Sync>;

/// What an engine is built from. Tests bring their own.
pub struct Parts {
    pub clock: Clock,
    pub platform: Platform,
    pub registry: Registry,
    pub jobs: Vec<Arc<dyn Job>>,
    /// Where the phone listener answers, on this PC only.
    pub phone_port: u16,
}

impl Parts {
    pub fn new(
        clock: impl Fn() -> Timestamp + Send + Sync + 'static,
        platform: Platform,
        phone_port: u16,
    ) -> Self {
        Self {
            clock: Box::new(clock),
            platform,
            registry: build_registry(),
            jobs: build_jobs(),
            phone_port,
        }
    }
}

/// The only list of areas.
pub fn build_registry() -> Registry {
    Registry::default()
}

/// The routes of every area.
fn build_routes() -> Router<Engine> {
    let routes = routes::routes();
    #[cfg(feature = "test-routes")]
    let routes = routes.merge(crate::core::test_routes::routes());
    routes
}

/// Every job of every area.
fn build_jobs() -> Vec<Arc<dyn Job>> {
    vec![
        #[cfg(feature = "test-routes")]
        Arc::new(crate::core::test_routes::TestBeat),
    ]
}

#[derive(Clone)]
pub struct Engine {
    pub(crate) database: Database,
    pub(crate) services: Arc<Services>,
    pub(crate) jobs: Arc<Jobs>,
    pub(crate) phone: Arc<PhoneAccess>,
    /// The data folder.
    pub(crate) home: Arc<Path>,
    owner: Id,
    clock: Arc<Clock>,
}

impl Engine {
    /// The log first, then the data. The error is the text for the message box.
    pub fn start(config: Result<Config>, platform: Platform) -> std::result::Result<Self, String> {
        // A folder that was refused gets no file either.
        let Config { home, port } = config.map_err(|error| error.message)?;
        start_log(&home)
            .and_then(|()| Self::open(&home, Parts::new(Timestamp::now, platform, port)))
            .map_err(|error| {
                let reason = explain_start_failure(&error, &home);
                match save_start_error(&home, &error) {
                    Ok(file) => format!("{reason}\n\nDetails: {}", file.display()),
                    Err(_) => reason,
                }
            })
    }

    /// Opens the database in the data folder, and makes both if they aren't there.
    pub fn open(home: &Path, parts: Parts) -> Result<Self> {
        let data = home.join("data");
        std::fs::create_dir_all(&data)?;
        let database = Database::open(&data.join("app.db"), &MIGRATIONS)?;
        Ok(Self {
            owner: database.find_or_make_owner((parts.clock)())?,
            database,
            services: Arc::new(Services {
                registry: parts.registry,
                platform: parts.platform,
            }),
            jobs: Arc::new(Jobs::new(parts.jobs)),
            phone: Arc::new(PhoneAccess::new(parts.phone_port)),
            home: home.into(),
            clock: Arc::new(parts.clock),
        })
    }

    /// The only clock of the engine. Tests move it.
    /// Whole seconds, because moments are compared as text in the database, where `:00.5Z` comes before `:00Z`.
    pub fn now(&self) -> Timestamp {
        let now = (self.clock)();
        Timestamp::from_second(now.as_second()).unwrap_or(now)
    }

    /// Whose data a request is about. One owner on each PC, so it is the same for the window and the phone.
    pub fn owner_of(&self, _caller: &Caller) -> Id {
        self.owner.clone()
    }

    /// For tests with several owners, until there is more than one on a PC.
    #[cfg(feature = "test-routes")]
    pub fn with_owner(&self, owner: Id) -> Self {
        Self {
            owner,
            ..self.clone()
        }
    }

    /// The same routes for both ways in. That of the phone lets only the approved phone through.
    pub fn router(&self, caller: Caller) -> Router {
        build_router(self.clone(), build_routes(), caller)
    }

    /// Where the phone listener answers now, if it does.
    pub fn phone_address(&self) -> Option<SocketAddr> {
        self.phone.address()
    }
}

/// Calls a route directly, without a port.
pub async fn answer(router: Router, request: Request) -> Response {
    let Ok(response) = router.oneshot(request).await;
    response
}
