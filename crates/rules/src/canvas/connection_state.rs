use serde::Serialize;
use ts_rs::TS;

use super::expiry_reminder::is_ending;

/// Worked out whenever somebody asks, from saved facts and the current time, so that it can't be out of date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ConnectionState {
    Working,
    /// The token ends within a week, or it should have ended and Canvas still takes it.
    Expiring,
    /// Canvas refuses the login, or this PC has none.
    Expired,
    /// Canvas lets no app in.
    Blocked,
    Offline,
}

/// What Canvas said the last time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastTry {
    Worked,
    Refused,
    Blocked,
    NoAnswer,
}

/// The first one that is true counts. `days_left` is `None` for a login that isn't a token.
pub fn find_connection_state(
    has_login: bool,
    last_try: LastTry,
    days_left: Option<i32>,
) -> ConnectionState {
    match last_try {
        _ if !has_login => ConnectionState::Expired,
        LastTry::Refused => ConnectionState::Expired,
        LastTry::Blocked => ConnectionState::Blocked,
        LastTry::NoAnswer => ConnectionState::Offline,
        LastTry::Worked if days_left.is_some_and(is_ending) => ConnectionState::Expiring,
        LastTry::Worked => ConnectionState::Working,
    }
}
