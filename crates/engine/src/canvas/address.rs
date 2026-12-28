use reqwest::Url;

use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::public_fetch::{Network, has_login, read_ip};

const EXAMPLE: &str = "Type it like school.instructure.com.";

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
