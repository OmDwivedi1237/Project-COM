use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use serde::Serialize;
use ts_rs::TS;

use super::errors::AppError;

/// Who asks. Put into the request by the way in, never read from a header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Caller {
    Window,
    Phone,
}

impl<S: Sync> FromRequestParts<S> for Caller {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, AppError> {
        let caller = parts.extensions.get::<Self>().copied();
        caller.ok_or_else(|| AppError::internal("no way in said who asks"))
    }
}
