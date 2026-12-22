use crate::domain::errors::Error;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct ApiError {
    code: &'static str,
    message: String,
}

pub fn reject(status: StatusCode, code: &'static str, message: impl Into<String>) -> Response {
    (
        status,
        Json(ApiError {
            code,
            message: message.into(),
        }),
    )
        .into_response()
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        use StatusCode as S;
        let (status, code) = match &self {
            Self::InvalidEmail => (S::UNPROCESSABLE_ENTITY, "INVALID_EMAIL"),
            Self::WeakPassword => (S::UNPROCESSABLE_ENTITY, "WEAK_PASSWORD"),
            Self::InvalidUsername => (S::UNPROCESSABLE_ENTITY, "INVALID_USERNAME"),
            Self::InvalidProfile => (S::UNPROCESSABLE_ENTITY, "INVALID_PROFILE"),
            Self::EmailTaken => (S::CONFLICT, "EMAIL_ALREADY_EXISTS"),
            Self::UsernameTaken => (S::CONFLICT, "USERNAME_ALREADY_EXISTS"),
            Self::Initialized => (S::CONFLICT, "ADMIN_ALREADY_INITIALIZED"),
            Self::UserNotFound => (S::NOT_FOUND, "USER_NOT_FOUND"),
            Self::InvalidCredentials => (S::UNAUTHORIZED, "INVALID_CREDENTIALS"),
            Self::Unauthorized => (S::UNAUTHORIZED, "UNAUTHORIZED"),
            Self::Forbidden => (S::FORBIDDEN, "FORBIDDEN"),
            Self::InvalidPagination => (S::BAD_REQUEST, "INVALID_PAGINATION"),
            Self::Unexpected(err) => {
                tracing::error!(%err,"Request failed");
                (S::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR")
            }
        };
        reject(status, code, self.to_string())
    }
}
