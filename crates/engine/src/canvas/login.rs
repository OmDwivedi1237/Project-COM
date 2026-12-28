use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::core::errors::Result;
use crate::core::secret::Secret;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginKind {
    Token,
    OfficialLogin,
}

/// How the app proves to Canvas who the student is. Known only inside `canvas`, so that another way changes nothing else.
#[async_trait]
pub trait CanvasLogin: Send + Sync {
    fn kind(&self) -> LoginKind;
    /// Renews by itself when the access is about to end.
    async fn get_access(&self) -> Result<Secret>;
    /// `true`: try the request once more.
    async fn renew_after_refusal(&self) -> Result<bool>;
}
