use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, header};
use engine::app::{Engine, Parts, answer};
use engine::core::caller::Caller;
use engine::core::errors::Result;
use engine::core::jobs::Job;
use engine::core::owner_db::{OwnerDb, make_id};
use engine::core::public_fetch::Network;
use rules::ids::Id;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::fakes::{Asked, TestClock, make_fake_platform, use_mock_secrets};

/// Windows chooses a free one, so no test meets an app that runs on this PC.
pub const ANY_PORT: u16 = 0;

/// A folder of its own for one test, removed at the end. Its name is one that a student could choose.
pub struct TestFolder(PathBuf);

impl TestFolder {
    pub fn new() -> Self {
        let path =
            std::env::temp_dir().join(format!("study-app-test Übung {}", uuid::Uuid::new_v4()));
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
    network: Network,
    jobs: Vec<Arc<dyn Job>>,
    owners: BTreeMap<String, Id>,
    folder: TestFolder, // last, so that the database is closed before the folder goes
}

pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("the answer is JSON")
    }

    /// The words for the student, of an answer that has to be a refusal.
    pub fn problem(&self) -> String {
        let body = self.json();
        let words = body["error"]["message"].as_str();
        words.expect("the one error shape").to_owned()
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
    let mut parts = Parts::new(clock.reader(), platform, ANY_PORT);
    change(&mut parts);
    let network = parts.network.clone();
    let jobs = parts.jobs.clone();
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
        engine,
        clock,
        asked,
        network,
        jobs,
        owners,
        folder,
    }
}

/// The program has ended, and its data is still there.
pub struct ClosedApp {
    clock: TestClock,
    network: Network,
    jobs: Vec<Arc<dyn Job>>,
    owners: BTreeMap<String, Id>,
    folder: TestFolder,
}

impl ClosedApp {
    pub fn home(&self) -> &Path {
        self.folder.path()
    }

    /// One start, which may fail.
    pub fn try_open(&self) -> Result<(Engine, Asked)> {
        let (platform, asked) = make_fake_platform();
        let mut parts = Parts::new(self.clock.reader(), platform, ANY_PORT);
        parts.network = self.network.clone();
        parts.jobs = self.jobs.clone();
        Ok((Engine::open(self.home(), parts)?, asked))
    }

    /// "ana" is again the owner that the engine finds, which can be another one after a restore.
    pub fn open(mut self) -> RunningApp {
        let (engine, asked) = self.try_open().expect("the engine opens");
        let owner = engine.owner_of(&Caller::Window);
        self.owners.insert("ana".to_owned(), owner);
        RunningApp {
            engine,
            clock: self.clock,
            asked,
            network: self.network,
            jobs: self.jobs,
            owners: self.owners,
            folder: self.folder,
        }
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
    pub fn close(self) -> ClosedApp {
        let Self {
            clock,
            network,
            jobs,
            owners,
            folder,
            ..
        } = self;
        ClosedApp {
            clock,
            network,
            jobs,
            owners,
            folder,
        }
    }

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

    pub fn home(&self) -> &Path {
        self.folder.path()
    }

    pub async fn get(&self, path: &str) -> Answer {
        let owner = self.engine.owner_of(&Caller::Window);
        self.ask(&owner, "GET", path, None).await
    }

    /// As the window of this owner.
    pub async fn request(
        &self,
        owner: &str,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Answer {
        self.ask(self.owner(owner), method, path, body).await
    }

    async fn ask(&self, owner: &Id, method: &str, path: &str, body: Option<Value>) -> Answer {
        let request = Request::builder().method(method).uri(path);
        let request = match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        };
        let router = self.engine.with_owner(owner.clone()).router(Caller::Window);
        read_answer(router, request.expect("a valid request")).await
    }

    /// Exactly this request, by the way in of the window or of the phone.
    pub async fn send(&self, caller: Caller, request: Request<Body>) -> Answer {
        read_answer(self.engine.router(caller), request).await
    }
}

async fn read_answer(router: Router, request: Request<Body>) -> Answer {
    let response = answer(router, request).await;
    let status = response.status();
    let headers = response.headers().clone();
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .map(|value| value.to_str().expect("a readable content type").to_owned())
        .unwrap_or_default();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a whole body")
        .to_vec();
    Answer {
        status,
        headers,
        content_type,
        body,
    }
}
