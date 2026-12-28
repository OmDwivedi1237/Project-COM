use std::time::Duration;

use reqwest::Url;
use reqwest::header::CONTENT_TYPE;
use serde::Serialize;
use ts_rs::TS;

use super::endpoints::WHO_AM_I;
use crate::core::database::run_blocking;
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::public_fetch::{Network, has_login, read_ip};

const EXAMPLE: &str = "Type it like school.instructure.com.";
const TIMEOUT: Duration = Duration::from_secs(30);
/// It is always there when the internet is.
const KNOWN_NAME: &str = "instructure.com";

/// What the student typed, as the one origin that the login is ever sent to: `https://school.instructure.com`.
pub fn normalize_address(typed: &str, network: &Network) -> Result<String> {
    let typed = typed.trim();
    let full = if typed.contains("://") {
        typed.to_owned()
    } else {
        format!("https://{typed}")
    };
    let url =
        Url::parse(&full).map_err(|_| refuse(&format!("This is not a web address. {EXAMPLE}")))?;
    let origin = url.origin().ascii_serialization();
    if has_login(&url) {
        return Err(refuse(&format!(
            "The address must not have a user name in it. {EXAMPLE}"
        )));
    }
    if network.is_test_origin(&url) {
        return Ok(origin);
    }
    if url.scheme() != "https" {
        return Err(refuse("The address must start with https://."));
    }
    let host = url.host_str().unwrap_or_default();
    // `localhost` has no dot, and `app.localhost` is this PC too. With a dot at the end it is another origin than the one
    // in Canvas's own addresses.
    let is_school = host.contains('.') && !host.ends_with('.') && !host.ends_with(".localhost");
    if read_ip(&url).is_some() || !is_school {
        return Err(refuse(&format!(
            "This is not the address of a school. {EXAMPLE}"
        )));
    }
    Ok(origin)
}

fn refuse(words: &str) -> AppError {
    AppError::new(ErrorCode::BadRequest, words)
}

/// An address where Canvas has answered.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct CanvasAddress {
    origin: String,
    pub(super) host: String,
    /// Where the student makes a token.
    token_page: String,
}

impl CanvasAddress {
    pub(super) fn new(origin: String) -> Result<Self> {
        let url = Url::parse(&origin).map_err(AppError::internal)?;
        Ok(Self {
            host: url.host_str().unwrap_or_default().to_owned(),
            token_page: format!("{origin}/profile/settings"),
            origin,
        })
    }
}

/// Asks the address who the student is, without a login. Only Canvas refuses that in its own way.
pub async fn find_canvas(typed: &str, network: &Network) -> Result<String> {
    let origin = normalize_address(typed, network)?;
    let url = Url::parse(&format!("{origin}{WHO_AM_I}")).map_err(AppError::internal)?;
    let host = url.host_str().unwrap_or_default().to_owned();
    let request = network.make_client()?.get(url).timeout(TIMEOUT);
    let answer = match request.send().await {
        Ok(answer) => answer,
        Err(error) => {
            return Err(AppError {
                source: Some(error.without_url().into()),
                ..explain_silence(host, network).await?
            });
        }
    };
    let content_type = answer.headers().get(CONTENT_TYPE);
    let content_type = content_type.and_then(|value| value.to_str().ok());
    let content_type = content_type.unwrap_or_default();
    let words = match answer.status().as_u16() {
        401 | 403 if content_type.starts_with("application/json") => return Ok(origin),
        429 | 500..=510 => {
            let words = format!("{host} has a problem of its own right now. Try again later.");
            return Err(AppError::new(ErrorCode::Offline, &words));
        }
        // The page of a wifi, or a website that shows a page for every address. Nobody can tell from here.
        200..=399 | 401 | 403 | 511 if !content_type.starts_with("application/json") => {
            let words = format!(
                "A web page answered instead of Canvas. If this wifi has a page to sign in, do that first. If not, check the address. {EXAMPLE}"
            );
            return Err(AppError::new(ErrorCode::Offline, &words));
        }
        _ => format!("{host} is not a Canvas. Check the address. {EXAMPLE}"),
    };
    Err(AppError::new(ErrorCode::WrongAddress, &words))
}

/// If only this name can't be found, it is wrong. If Canvas's own name can't be found either, the internet is gone.
async fn explain_silence(host: String, network: &Network) -> Result<AppError> {
    let network = network.clone();
    let look_up = move || {
        let is_missing = network.find_public_addresses(&host).is_err();
        if is_missing && network.find_public_addresses(KNOWN_NAME).is_ok() {
            let words = format!("There is no {host} on the internet. Check the address. {EXAMPLE}");
            return AppError::new(ErrorCode::WrongAddress, &words);
        }
        let words = format!(
            "{host} can't be reached. Check the internet connection and the address. If this wifi has a page to sign in, do that first."
        );
        AppError::new(ErrorCode::Offline, &words)
    };
    run_blocking(move || Ok(look_up())).await
}
