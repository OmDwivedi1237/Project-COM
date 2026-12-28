use std::error::Error;
use std::fmt;
use std::io::ErrorKind;
use std::path::Path;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

/// The message of an error that has no words of its own.
pub const GENERAL_WORDS: &str = "Something went wrong in the app. Try again.";

/// Each area adds its own here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ErrorCode {
    BadRequest,
    NotFound,
    Forbidden,
    Conflict,
    Offline,
    LoginRefused,
    /// The login works, but this page of Canvas is closed.
    Blocked,
    /// Canvas lets no app in.
    BlockedBySchool,
    CanvasBusy,
    /// No Canvas answers at the address that the student typed.
    WrongAddress,
    /// The new token is of another person.
    DifferentCanvasUser,
    TooLarge,
    /// A file that the app doesn't store. It opens in Canvas.
    TooLargeLinkOnly,
    Internal,
}

#[derive(Debug)]
pub struct AppError {
    pub code: ErrorCode,
    /// For the student: what happened, and what to do.
    pub message: String,
    /// For the log only: ids and names of steps, never contents.
    pub context: Vec<(&'static str, String)>,
    /// For the log only.
    pub source: Option<Box<dyn Error + Send + Sync>>,
}

pub type Result<T> = std::result::Result<T, AppError>;

impl AppError {
    pub fn new(code: ErrorCode, message: &str) -> Self {
        Self {
            code,
            message: message.to_owned(),
            context: Vec::new(),
            source: None,
        }
    }

    pub fn internal(source: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self {
            source: Some(source.into()),
            ..Self::new(ErrorCode::Internal, GENERAL_WORDS)
        }
    }

    pub fn has_own_words(&self) -> bool {
        self.message != GENERAL_WORDS
    }

    fn file_problem(&self) -> Option<ErrorKind> {
        let source = self.source.as_ref()?;
        Some(source.downcast_ref::<std::io::Error>()?.kind())
    }

    fn database_problem(&self) -> Option<rusqlite::ErrorCode> {
        let source = self.source.as_ref()?;
        source
            .downcast_ref::<rusqlite::Error>()?
            .sqlite_error_code()
    }

    pub fn is_disk_full(&self) -> bool {
        self.file_problem() == Some(ErrorKind::StorageFull)
            || self.database_problem() == Some(rusqlite::ErrorCode::DiskFull)
    }

    pub fn is_database_damaged(&self) -> bool {
        use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
        matches!(
            self.database_problem(),
            Some(DatabaseCorrupt | NotADatabase)
        )
    }

    /// Everything for the log except the code: the context, then each cause down to the first one.
    pub fn describe_cause(&self) -> String {
        let context = self.context.iter();
        let mut parts: Vec<_> = context
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        let mut next = self.source();
        while let Some(cause) = next {
            parts.push(cause.to_string());
            next = cause.source();
        }
        parts.join(": ")
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_deref().map(|source| source as _)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        Self::internal(error)
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self::internal(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match self.code {
            ErrorCode::BadRequest | ErrorCode::WrongAddress => StatusCode::BAD_REQUEST,
            ErrorCode::NotFound => StatusCode::NOT_FOUND,
            ErrorCode::Forbidden => StatusCode::FORBIDDEN,
            ErrorCode::Conflict | ErrorCode::DifferentCanvasUser => StatusCode::CONFLICT,
            ErrorCode::Offline => StatusCode::SERVICE_UNAVAILABLE,
            ErrorCode::LoginRefused
            | ErrorCode::Blocked
            | ErrorCode::BlockedBySchool
            | ErrorCode::CanvasBusy => StatusCode::BAD_GATEWAY,
            ErrorCode::TooLarge | ErrorCode::TooLargeLinkOnly => StatusCode::PAYLOAD_TOO_LARGE,
            ErrorCode::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if self.source.is_some() || !self.context.is_empty() {
            tracing::error!(code = ?self.code, cause = self.describe_cause(), "request failed");
        }
        (
            status,
            Json(json!({ "error": { "code": self.code, "message": self.message } })),
        )
            .into_response()
    }
}

/// The reason in the message box when the app can't start. The words of the error win if it has some of its own.
pub fn explain_start_failure(error: &AppError, home: &Path) -> String {
    if error.has_own_words() {
        return error.message.clone();
    }
    if error.is_disk_full() {
        return "The disk is full. Free some space, then start the app again.".to_owned();
    }
    if error.is_database_damaged() {
        return format!(
            "The app's database is damaged. Rename the folder {}, start the app again, then restore a backup in Settings.",
            home.join("data").display()
        );
    }
    let is_unusable = matches!(
        error.database_problem(),
        Some(
            rusqlite::ErrorCode::CannotOpen
                | rusqlite::ErrorCode::ReadOnly
                | rusqlite::ErrorCode::PermissionDenied
                | rusqlite::ErrorCode::SystemIoFailure
        )
    );
    if error.file_problem().is_some() || is_unusable {
        return format!(
            "The app can't use its data folder. Check that {} is a folder that you may write to, then start the app again.",
            home.display()
        );
    }
    "Something went wrong while the app was starting. Start it again.".to_owned()
}
