//! One error type for the whole API. Every error is returned as JSON: `{ "error": "message" }`.

use actix_web::{http::StatusCode, HttpResponse, ResponseError};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("Please sign in")]
    Unauthorized,
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("Internal server error")]
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

/// Shorthand for a 400 with a user-facing message.
pub fn bad<T>(msg: impl Into<String>) -> AppResult<T> {
    Err(AppError::BadRequest(msg.into()))
}

pub fn not_found(what: &str) -> AppError {
    AppError::NotFound(format!("{what} not found"))
}

pub fn forbidden() -> AppError {
    AppError::Forbidden("Not available for this role".into())
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(serde_json::json!({ "error": self.to_string() }))
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match &e {
            sqlx::Error::RowNotFound => AppError::NotFound("Record not found".into()),
            sqlx::Error::Database(db) => match db.code().as_deref() {
                Some("23505") => AppError::Conflict("This entry already exists".into()),
                Some("23503") => AppError::BadRequest("The record is linked to other data (or a referenced record does not exist)".into()),
                Some("23514") | Some("22P02") | Some("22007") | Some("22008") => AppError::BadRequest("Invalid value".into()),
                _ => {
                    log::error!("database error: {e}");
                    AppError::Internal(e.to_string())
                }
            },
            _ => {
                log::error!("database error: {e}");
                AppError::Internal(e.to_string())
            }
        }
    }
}
