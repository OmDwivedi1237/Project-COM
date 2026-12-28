//! Stands in for the official login of a school: an access that ends after an hour, and a renewal that gives a new one.
//! Never a part of the app, only the proof that another login changes nothing else.
use async_trait::async_trait;
use engine::canvas::login::{CanvasLogin, LoginKind};
use engine::core::errors::{AppError, ErrorCode, Result};
use engine::core::secret::Secret;
use jiff::{SignedDuration, Timestamp};
use tokio::sync::Mutex;

use crate::fake_canvas::state::{RENEWAL_OF_SAM, SharedState, change_state};

const RENEWS_BEFORE_END: SignedDuration = SignedDuration::from_mins(5);

pub struct SimulatedOfficialLogin {
    canvas: SharedState,
    renewal: Secret,
    /// `None` before the first question.
    access: Mutex<Option<Access>>,
}

struct Access {
    text: Secret,
    ends_at: Timestamp,
}

impl SimulatedOfficialLogin {
    pub fn new(canvas: SharedState) -> Self {
        Self {
            canvas,
            renewal: Secret::new(RENEWAL_OF_SAM),
            access: Mutex::new(None),
        }
    }

    /// A list may be given up in the middle of this. The renewal stays the same, so the next question simply asks again.
    async fn renew(&self) -> Option<Access> {
        let takes = change_state(&self.canvas, |canvas| canvas.renewal_takes);
        tokio::time::sleep(takes).await;
        let renewed = change_state(&self.canvas, |canvas| canvas.renew(self.renewal.reveal()));
        renewed.map(|(text, ends_at)| Access {
            text: Secret::new(text),
            ends_at,
        })
    }
}

#[async_trait]
impl CanvasLogin for SimulatedOfficialLogin {
    fn kind(&self) -> LoginKind {
        LoginKind::OfficialLogin
    }

    async fn get_access(&self) -> Result<Secret> {
        let mut access = self.access.lock().await;
        let now = change_state(&self.canvas, |canvas| canvas.clock.now());
        let is_fresh = |access: &&Access| now + RENEWS_BEFORE_END <= access.ends_at;
        if let Some(fresh) = access.as_ref().filter(is_fresh) {
            return Ok(Secret::new(fresh.text.reveal()));
        }
        let new = self.renew().await.ok_or_else(|| {
            AppError::new(
                ErrorCode::LoginRefused,
                "Your school has ended this login. Log in again.",
            )
        })?;
        let text = Secret::new(new.text.reveal());
        *access = Some(new);
        Ok(text)
    }

    async fn renew_after_refusal(&self) -> Result<bool> {
        let mut access = self.access.lock().await;
        let new = self.renew().await;
        let is_renewed = new.is_some();
        if is_renewed {
            *access = new;
        }
        Ok(is_renewed)
    }
}

/// Makes two tests out of one body, `with_a_token` and `with_the_official_login`, so that a failure names the login.
#[macro_export]
macro_rules! describe_for_each_login {
    ($($(#[$note:meta])* async fn $name:ident($login:ident: LoginKind) $body:block)+) => {$(
        $(#[$note])*
        mod $name {
            use super::*;

            async fn check($login: LoginKind) $body

            #[tokio::test]
            async fn with_a_token() {
                check(LoginKind::Token).await;
            }

            #[tokio::test]
            async fn with_the_official_login() {
                check(LoginKind::OfficialLogin).await;
            }
        }
    )+};
}
