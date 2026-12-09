//! Jeden typ błędu API (`ApiError`) z poprawnymi statusami HTTP.
//! Odpowiedź: {"error": {"code": "...", "message": "..."}}.
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("nieautoryzowany")]
    Unauthorized,
    #[error("brak dostępu")]
    Forbidden,
    #[error("nie znaleziono: {0}")]
    NotFound(String),
    #[error("błąd walidacji: {0}")]
    Validation(String),
    #[error("konflikt: {0}")]
    Conflict(String),
    #[error("za dużo prób — spróbuj ponownie za chwilę")]
    RateLimited,
    #[error("błąd wewnętrzny")]
    Internal(#[from] anyhow::Error),
}

#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: String,
}

impl ApiError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn not_found(what: impl Into<String>) -> Self {
        Self::NotFound(what.into())
    }

    #[allow(dead_code)]
    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }

    /// Z błędu bazy: unikalność -> 409, reszta -> 500 (bez wycieku szczegółów SQL).
    pub fn from_db(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db_err) = &err {
            if db_err.is_unique_violation() {
                return Self::Conflict("rekord już istnieje".to_string());
            }
        }
        tracing::error!(error = %err, "błąd bazy danych");
        Self::Internal(anyhow::anyhow!("błąd bazy danych: {err}"))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            Self::Validation(_) => (StatusCode::BAD_REQUEST, "validation_error"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::RateLimited => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        };
        // Wiadomość dla klienta: bez szczegółów wewnętrznych (np. treść SQL).
        let message = match &self {
            Self::Internal(_) => "błąd wewnętrzny serwera".to_string(),
            _ => self.to_string(),
        };
        let body = Json(ErrorBody {
            error: ErrorDetail { code, message },
        });
        (status, body).into_response()
    }
}

/// Skrót: wynik handlera.
pub type ApiResult<T> = Result<T, ApiError>;
