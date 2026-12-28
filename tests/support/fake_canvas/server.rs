//! Answers what a test has written down for each address, or what `answer_with` finds, and remembers what it was asked.
use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header;
use axum::response::Response;
use engine::core::public_fetch::Network;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

#[derive(Debug, Clone, Default)]
pub struct FakeAnswer {
    status: u16,
    headers: Vec<(&'static str, String)>,
    pub(super) body: String,
    is_silent: bool,
}

impl FakeAnswer {
    pub fn json(body: impl ToString) -> Self {
        Self::status(200, body)
    }

    pub fn status(status: u16, body: impl ToString) -> Self {
        Self {
            status,
            body: body.to_string(),
            ..Self::default()
        }
    }

    pub fn redirect(to: impl ToString) -> Self {
        Self::status(302, "").with("location", to)
    }

    /// Takes the question and never says anything.
    pub fn silence() -> Self {
        Self {
            is_silent: true,
            ..Self::default()
        }
    }

    pub fn with(mut self, name: &'static str, value: impl ToString) -> Self {
        self.headers.push((name, value.to_string()));
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Asked {
    pub method: String,
    /// The path with its query.
    pub address: String,
    pub authorization: Option<String>,
}

type Answerer = Box<dyn Fn(&Asked) -> FakeAnswer + Send + Sync>;

#[derive(Default)]
struct Memory {
    answerer: Option<Answerer>,
    answers: BTreeMap<String, VecDeque<FakeAnswer>>,
    asked: Vec<Asked>,
    open: usize,
    most_open: usize,
}

type Shared = Arc<Mutex<Memory>>;

pub struct FakeServer {
    /// `http://127.0.0.1:4711`
    pub origin: String,
    memory: Shared,
    task: JoinHandle<()>,
}

impl Drop for FakeServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn lock(memory: &Shared) -> MutexGuard<'_, Memory> {
    memory.lock().unwrap_or_else(PoisonError::into_inner)
}

impl FakeServer {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let address = listener.local_addr().expect("an address");
        let memory = Shared::default();
        let router = Router::new()
            .fallback(answer)
            .with_state(Arc::clone(&memory));
        let task = tokio::spawn(async move {
            axum::serve(listener, router).await.expect("the server");
        });
        Self {
            origin: format!("http://{address}"),
            memory,
            task,
        }
    }

    /// One after the other. The last one stays. What has no answer is a 404.
    pub fn on(&self, address: &str, answers: impl IntoIterator<Item = FakeAnswer>) -> &Self {
        let answers = answers.into_iter().collect();
        lock(&self.memory)
            .answers
            .insert(address.to_owned(), answers);
        self
    }

    /// For every address without an answer of its own.
    pub(super) fn answer_with(
        &self,
        answerer: impl Fn(&Asked) -> FakeAnswer + Send + Sync + 'static,
    ) {
        lock(&self.memory).answerer = Some(Box::new(answerer));
    }

    pub fn asked(&self) -> Vec<Asked> {
        lock(&self.memory).asked.clone()
    }

    pub fn asked_addresses(&self) -> Vec<String> {
        let asked = self.asked().into_iter();
        asked.map(|asked| asked.address).collect()
    }

    /// The most requests that were open at the same moment.
    pub fn most_at_once(&self) -> usize {
        lock(&self.memory).most_open
    }
}

/// Lets the app reach these servers and no other place, not even by a name.
pub fn allow_only(servers: &[&FakeServer]) -> Network {
    allow_with_names(servers, |_| Err(io::ErrorKind::NotFound.into()))
}

pub fn allow_with_names(
    servers: &[&FakeServer],
    look_up: impl Fn(&str) -> io::Result<Vec<IpAddr>> + Send + Sync + 'static,
) -> Network {
    let origins = servers.iter().map(|server| server.origin.clone());
    Network::for_tests(origins.collect(), look_up)
}

async fn answer(State(memory): State<Shared>, request: Request) -> Response {
    let answer = {
        let mut memory = lock(&memory);
        memory.open += 1;
        memory.most_open = memory.most_open.max(memory.open);
        let authorization = request.headers().get(header::AUTHORIZATION);
        let asked = Asked {
            method: request.method().to_string(),
            address: request.uri().to_string(),
            authorization: authorization.map(|it| it.to_str().expect("text").to_owned()),
        };
        memory.asked.push(asked.clone());
        match memory.answers.get_mut(&asked.address) {
            Some(answers) if answers.len() > 1 => answers.pop_front(),
            Some(answers) => answers.front().cloned(),
            None => memory.answerer.as_ref().map(|answerer| answerer(&asked)),
        }
    };
    // Long enough for a second request to come in, if the app sent one.
    tokio::time::sleep(Duration::from_millis(5)).await;
    lock(&memory).open -= 1;
    let answer = answer.unwrap_or_else(|| FakeAnswer::status(404, "{}"));
    if answer.is_silent {
        std::future::pending::<()>().await;
    }
    let mut response = Response::builder().status(answer.status);
    for (name, value) in answer.headers {
        response = response.header(name, value.into_bytes());
    }
    response.body(Body::from(answer.body)).expect("an answer")
}

/// Sends exactly these bytes to everyone who asks, and hangs up. For answers that no real server would send.
pub async fn start_raw_server(bytes: &'static [u8]) -> FakeServer {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
    let address = listener.local_addr().expect("an address");
    let task = tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            // What was asked has to be taken first, or Windows cuts the connection instead of ending it.
            let _ = stream.read(&mut [0; 4096]).await;
            let _ = stream.write_all(bytes).await;
            let _ = stream.shutdown().await;
        }
    });
    FakeServer {
        origin: format!("http://{address}"),
        memory: Shared::default(),
        task,
    }
}
