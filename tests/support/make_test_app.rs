use std::path::{Path, PathBuf};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use engine::app::{Engine, answer};
use jiff::Timestamp;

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

/// The engine on a real database file, without a window and without a port.
pub struct TestApp {
    pub engine: Engine,
    router: Router,
    _folder: TestFolder, // last, so that the database is closed before the folder goes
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

pub fn make_test_app() -> TestApp {
    let folder = TestFolder::new();
    let engine =
        Engine::open(folder.path(), Timestamp::now).expect("the engine opens in an empty folder");
    TestApp {
        router: engine.router(),
        engine,
        _folder: folder,
    }
}

impl TestApp {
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
