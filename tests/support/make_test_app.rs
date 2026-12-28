use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use engine::app::{Engine, Parts, answer};
use engine::core::caller::Caller;
use engine::core::errors::Result;
use engine::core::owner_db::{OwnerDb, make_id};
use rules::ids::Id;
use rusqlite::Connection;
use serde_json::json;

use crate::fakes::{Asked, TestClock, make_fake_platform, use_mock_secrets};

/// A folder of its own for one test, removed at the end.
pub struct TestFolder(PathBuf);

impl TestFolder {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!("study-app-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).expect("the temporary folder can be made");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Default for TestFolder {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        // A folder that is left behind in the temporary folder does no harm.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What a test wants to start with.
pub struct TestApp<'a> {
    pub now: &'a str,
    /// Names that the test uses. The first one is the owner that the engine made at its first start.
    pub owners: &'a [&'a str],
}

impl Default for TestApp<'_> {
    fn default() -> Self {
        Self {
            now: "2026-10-06T12:00:00Z",
            owners: &["ana"],
        }
    }
}

/// The engine on a real database file, without a window, a port or the network.
pub struct RunningApp {
    pub engine: Engine,
    pub clock: TestClock,
    pub asked: Asked,
    owners: BTreeMap<String, Id>,
    router: Router,
    folder: TestFolder, // last, so that the database is closed before the folder goes
}

pub struct Answer {
    pub status: StatusCode,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).expect("the answer is JSON")
    }
}

pub async fn make_test_app(wanted: TestApp<'_>) -> RunningApp {
    make_test_app_with(wanted, |_| {}).await
}

/// `change` replaces or adds parts, like an undo of the test's own.
pub async fn make_test_app_with(
    wanted: TestApp<'_>,
    change: impl FnOnce(&mut Parts),
) -> RunningApp {
    use_mock_secrets();
    let folder = TestFolder::new();
    let clock = TestClock::new(wanted.now.parse().expect("a moment"));
    let (platform, asked) = make_fake_platform();
    let mut parts = Parts::new(clock.reader(), platform);
    change(&mut parts);
    let engine = Engine::open(folder.path(), parts).expect("the engine opens in an empty folder");

    let mut owners = BTreeMap::new();
    for name in wanted.owners {
        let id = if owners.is_empty() {
            engine.owner_of(&Caller::Window)
        } else {
            add_owner(&engine, name).await
        };
        owners.insert((*name).to_owned(), id);
    }
    RunningApp {
        router: engine.router(),
        engine,
        clock,
        asked,
        owners,
        folder,
    }
}

async fn add_owner(engine: &Engine, name: &str) -> Id {
    let id = make_id();
    let row = json!({ "label": name, "created_at": engine.now() });
    let sql = "INSERT INTO owner (id, label, created_at) VALUES (:owner_id, :label, :created_at)";
    let added = engine.with_db(&id, move |db| db.run(sql, row)).await;
    assert_eq!(added.expect("the owner is added"), 1);
    id
}

impl RunningApp {
    pub fn owner(&self, name: &str) -> &Id {
        self.owners.get(name).expect("one of the owners of TestApp")
    }

    /// For a call that has to work.
    pub async fn db<T: Send + 'static>(
        &self,
        owner: &str,
        work: impl FnOnce(&OwnerDb) -> Result<T> + Send + 'static,
    ) -> T {
        self.try_db(owner, work).await.expect("the call works")
    }

    pub async fn try_db<T: Send + 'static>(
        &self,
        owner: &str,
        work: impl FnOnce(&OwnerDb) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        self.engine.with_db(self.owner(owner), work).await
    }

    pub fn move_clock(&self, now: &str) {
        self.clock.move_to(now.parse().expect("a moment"));
    }

    /// What the ticker does each minute, and waits until the jobs that it started have ended.
    pub async fn run_due_jobs(&self) {
        for job in self.engine.check_jobs().await.expect("the check works") {
            job.await.expect("a job never takes its task down");
        }
    }

    /// A second way into the database file, without the owner rule: for tables that no migration has.
    pub fn open_raw(&self) -> Connection {
        let file = self.folder.path().join("data").join("app.db");
        Connection::open(file).expect("the database file")
    }

    pub async fn get(&self, path: &str) -> Answer {
        self.request(
            Request::get(path)
                .body(Body::empty())
                .expect("a valid request"),
        )
        .await
    }

    pub async fn request(&self, request: Request<Body>) -> Answer {
        let response = answer(self.router.clone(), request).await;
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .map(|value| value.to_str().expect("a readable content type").to_owned())
            .unwrap_or_default();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("a whole body")
            .to_vec();
        Answer {
            status,
            content_type,
            body,
        }
    }
}
