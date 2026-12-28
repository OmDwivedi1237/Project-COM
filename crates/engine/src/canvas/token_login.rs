use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::Date;

use super::login::{CanvasLogin, LoginKind};
use crate::core::errors::Result;
use crate::core::owner_db::OwnerDb;
use crate::core::secret::Secret;
use crate::core::secret_store::{read_secret, save_secret};

/// The name of its entry in the store of Windows.
pub(super) const TOKEN: &str = "canvas_token";
const TOKEN_LABEL: &str = "Canvas token";

/// The entry has three lines: the address that the token may be sent to, its last day, and the token. The address in the
/// database can come from a backup that somebody has changed, so it alone never decides where the token goes.
pub(super) fn save_token(
    db: &OwnerDb,
    origin: &str,
    expires_on: Date,
    token: &Secret,
    now: Timestamp,
) -> Result<()> {
    let entry = Secret::new(format!("{origin}\n{expires_on}\n{}", token.reveal()));
    save_secret(db, TOKEN, TOKEN_LABEL, &entry, now)
}

/// What the store of this PC has for one address.
pub(super) enum StoredToken {
    Ready(Secret, Date),
    /// Why not, for the student. Until the student has typed the address, nothing says that it is the right one.
    Absent(&'static str),
}

const IS_MISSING: &str =
    "The Canvas token is missing on this PC. Enter a new one with \"Replace token\" in Settings.";
const IS_FOR_ANOTHER_ADDRESS: &str = "The address of Canvas is not the one your token was made for. The restored data may have been changed. Enter a new token with \"Replace token\" in Settings, or restore another backup.";

pub(super) fn read_token(db: &OwnerDb, origin: &str) -> Result<StoredToken> {
    let entry = read_secret(db, TOKEN)?;
    Ok(match entry.as_ref().and_then(read_lines) {
        None => StoredToken::Absent(IS_MISSING),
        Some((its_origin, ..)) if its_origin != origin => {
            StoredToken::Absent(IS_FOR_ANOTHER_ADDRESS)
        }
        Some((_, expires_on, token)) => StoredToken::Ready(token, expires_on),
    })
}

fn read_lines(entry: &Secret) -> Option<(&str, Date, Secret)> {
    let (origin, rest) = entry.reveal().split_once('\n')?;
    let (expires_on, token) = rest.split_once('\n')?;
    Some((origin, expires_on.parse().ok()?, make_token(token)?))
}

/// `None` if it can't be a whole one. Before it is a `Secret`, because the log would hide even a single letter everywhere
/// from then on.
pub(super) fn make_token(text: &str) -> Option<Secret> {
    let token = text.trim();
    let is_whole =
        (10..=2000).contains(&token.len()) && token.bytes().all(|sign| sign.is_ascii_graphic());
    is_whole.then(|| Secret::new(token))
}

/// The token that the student made in Canvas. Nothing can renew it but the student.
pub struct TokenLogin {
    token: Secret,
}

impl TokenLogin {
    pub fn new(token: Secret) -> Self {
        Self { token }
    }
}

#[async_trait]
impl CanvasLogin for TokenLogin {
    fn kind(&self) -> LoginKind {
        LoginKind::Token
    }

    async fn get_access(&self) -> Result<Secret> {
        Ok(Secret::new(self.token.reveal()))
    }

    async fn renew_after_refusal(&self) -> Result<bool> {
        Ok(false)
    }
}
