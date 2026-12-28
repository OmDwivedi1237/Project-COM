use async_trait::async_trait;

use super::login::{CanvasLogin, LoginKind};
use crate::core::errors::Result;
use crate::core::secret::Secret;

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
