//! The way out to addresses that come from outside, and the name lookup for every request of the app.
use std::io;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Bytes;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::header::{CONTENT_TYPE, LOCATION};
use reqwest::{Client, Response, Url, redirect};

use super::errors::{AppError, ErrorCode, Result};
use super::public_address::is_public;

const HTTPS_PORT: u16 = 443;
const MOST_REDIRECTS: usize = 5;

type LookUp = dyn Fn(&str) -> io::Result<Vec<IpAddr>> + Send + Sync;

/// How names become addresses. Handed in when the engine is built, so that no test touches the net.
#[derive(Clone)]
pub struct Network {
    look_up: Arc<LookUp>,
    /// Origins like `http://127.0.0.1:4711`, where a test has its own server. Always empty in the app.
    test_origins: Vec<String>,
}

impl Network {
    /// Knows no name, so nothing can be reached.
    pub fn closed() -> Self {
        Self {
            look_up: Arc::new(|_| Err(io::ErrorKind::NotConnected.into())),
            test_origins: Vec::new(),
        }
    }

    /// Asks Windows.
    pub fn open() -> Self {
        let look_up = |host: &str| {
            let found = (host, HTTPS_PORT).to_socket_addrs()?;
            Ok(found.map(|address| address.ip()).collect())
        };
        Self {
            look_up: Arc::new(look_up),
            test_origins: Vec::new(),
        }
    }

    #[cfg(feature = "test-routes")]
    pub fn for_tests(
        test_origins: Vec<String>,
        look_up: impl Fn(&str) -> io::Result<Vec<IpAddr>> + Send + Sync + 'static,
    ) -> Self {
        Self {
            look_up: Arc::new(look_up),
            test_origins,
        }
    }

    pub(crate) fn is_test_origin(&self, url: &Url) -> bool {
        self.test_origins
            .contains(&url.origin().ascii_serialization())
    }

    /// All addresses of a name, or an error if one of them is not public.
    pub fn find_public_addresses(&self, host: &str) -> io::Result<Vec<SocketAddr>> {
        let found = (self.look_up)(host)?;
        if found.is_empty() || !found.iter().copied().all(is_public) {
            return Err(io::Error::other(NotPublic));
        }
        Ok(found
            .into_iter()
            .map(|address| (address, HTTPS_PORT).into())
            .collect())
    }

    /// A new one for each request: a connection that is used again would skip the lookup, and a proxy would do its own.
    // shortcut: a network that only allows a proxy, or a school whose name leads to a private address, can't be reached,
    // until a student has one.
    pub(crate) fn make_client(&self) -> Result<Client> {
        Client::builder()
            .no_proxy()
            .redirect(redirect::Policy::none())
            .referer(false)
            .dns_resolver(PublicOnly(self.clone()))
            .user_agent(concat!("study-app/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|error| AppError::internal(error.without_url()))
    }
}

/// A connection goes to exactly these addresses, so a second answer of the name server can't bring in a private one.
struct PublicOnly(Network);

impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        let network = self.0.clone();
        Box::pin(async move {
            let look_up = move || network.find_public_addresses(name.as_str());
            let found = tokio::task::spawn_blocking(look_up).await??;
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

#[derive(Debug)]
struct NotPublic;

impl std::fmt::Display for NotPublic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the name leads to an address that is not public")
    }
}

impl std::error::Error for NotPublic {}

#[derive(Debug, Clone, Copy)]
pub struct FetchLimits {
    pub max_bytes: u64,
    /// For everything together: each redirect, and reading to the end.
    pub timeout: Duration,
}

/// An answer that is read bit by bit.
pub struct WebStream {
    response: Response,
    left_bytes: u64,
    pub content_type: Option<String>,
    pub final_host: String,
}

impl WebStream {
    pub(crate) fn new(response: Response, max_bytes: u64) -> Result<Self> {
        let content_type = response.headers().get(CONTENT_TYPE);
        let content_type = content_type.and_then(|value| value.to_str().ok());
        let stream = Self {
            left_bytes: max_bytes,
            content_type: content_type.map(str::to_owned),
            final_host: name_host(response.url()),
            response,
        };
        match stream.response.content_length() {
            Some(length) if length > max_bytes => Err(stream.too_large()),
            _ => Ok(stream),
        }
    }

    /// `None` at the end. An error means that what came so far is not the whole.
    pub async fn next_chunk(&mut self) -> Result<Option<Bytes>> {
        let chunk = self.response.chunk().await;
        let chunk = chunk.map_err(|error| explain_no_answer(&self.final_host, error))?;
        if let Some(chunk) = &chunk {
            let left = self.left_bytes.checked_sub(chunk.len() as u64);
            self.left_bytes = left.ok_or_else(|| self.too_large())?;
        }
        Ok(chunk)
    }

    fn too_large(&self) -> AppError {
        let words = format!("The file from {} is too large.", self.final_host);
        AppError::new(ErrorCode::TooLarge, &words)
    }
}

/// Opens an address that nobody has checked. Only `https`, and only on the public internet, also after a redirect.
pub async fn open_public_url(
    network: &Network,
    address: &str,
    limits: FetchLimits,
) -> Result<WebStream> {
    let end = Instant::now() + limits.timeout;
    let mut url = Url::parse(address).map_err(|_| refuse("This is not a web address."))?;
    for _ in 0..=MOST_REDIRECTS {
        check_public_url(network, &url)?;
        let host = name_host(&url);
        let left = end.saturating_duration_since(Instant::now());
        let request = network.make_client()?.get(url.clone()).timeout(left);
        let response = request.send().await;
        let response = response.map_err(|error| explain_no_answer(&host, error))?;
        match response.status().as_u16() {
            200 => return WebStream::new(response, limits.max_bytes),
            301 | 302 | 303 | 307 | 308 => url = find_redirect(&response)?,
            404 | 410 => {
                let words = format!("{host} doesn't have this any more.");
                return Err(AppError::new(ErrorCode::NotFound, &words));
            }
            status => {
                let words = format!("{host} didn't give the file. Try again later.");
                let mut error = AppError::new(ErrorCode::Offline, &words);
                error.context.push(("status", status.to_string()));
                return Err(error);
            }
        }
    }
    Err(refuse("This address leads on and on to other ones."))
}

fn check_public_url(network: &Network, url: &Url) -> Result<()> {
    if network.is_test_origin(url) {
        return Ok(());
    }
    if url.scheme() != "https" || url.port_or_known_default() != Some(HTTPS_PORT) {
        return Err(refuse("The address must start with https://."));
    }
    if has_login(url) {
        return Err(refuse("The address must not have a user name in it."));
    }
    // The name lookup is not asked for these.
    if read_ip(url).is_some_and(|ip| !is_public(ip)) {
        return Err(refuse_private(&name_host(url)));
    }
    Ok(())
}

pub(crate) fn has_login(url: &Url) -> bool {
    !url.username().is_empty() || url.password().is_some()
}

/// `Url` has already read `127.1` and `0x7f000001` as 127.0.0.1.
pub(crate) fn read_ip(url: &Url) -> Option<IpAddr> {
    let host = url.host_str()?;
    host.trim_matches(['[', ']']).parse().ok()
}

pub(crate) fn find_redirect(response: &Response) -> Result<Url> {
    let location = response.headers().get(LOCATION);
    let location = location.and_then(|value| value.to_str().ok());
    let next = location.and_then(|location| response.url().join(location).ok());
    next.ok_or_else(|| {
        let words = format!("{} leads to nowhere.", name_host(response.url()));
        AppError::new(ErrorCode::Offline, &words)
    })
}

/// The only part of an address that may stand in an error or in the log. The rest can be a key to the file.
fn name_host(url: &Url) -> String {
    url.host_str().unwrap_or("this address").to_owned()
}

fn refuse(words: &str) -> AppError {
    AppError::new(ErrorCode::BadRequest, words)
}

fn refuse_private(host: &str) -> AppError {
    let words = format!("{host} is not on the public internet, so the app doesn't open it.");
    refuse(&words)
}

fn explain_no_answer(host: &str, error: reqwest::Error) -> AppError {
    if leads_to_private(&error) {
        return refuse_private(host);
    }
    let words = format!("{host} can't be reached. Check the internet connection, then try again.");
    AppError {
        source: Some(error.without_url().into()),
        ..AppError::new(ErrorCode::Offline, &words)
    }
}

fn leads_to_private(error: &reqwest::Error) -> bool {
    let mut next: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(cause) = next {
        let inner = cause
            .downcast_ref::<io::Error>()
            .and_then(|it| it.get_ref());
        if inner.is_some_and(|inner| inner.is::<NotPublic>()) {
            return true;
        }
        next = cause.source();
    }
    false
}
