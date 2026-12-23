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
    /// The submitted value for a username or email conflict, otherwise null.
    #[schema(required)]
    data: Option<ErrorData>,
}

#[derive(Serialize, ToSchema)]
#[serde(untagged)]
enum ErrorData {
    Username { username: String },
    Email { email: String },
}

pub fn reject(status: StatusCode, code: &'static str, message: impl Into<String>) -> Response {
    reject_with_data(status, code, message.into(), None)
}

fn reject_with_data(
    status: StatusCode,
    code: &'static str,
    message: String,
    data: Option<ErrorData>,
) -> Response {
    (
        status,
        Json(ApiError {
            code,
            message,
            data,
        }),
    )
        .into_response()
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        use StatusCode as S;
        let message = self.to_string();
        let (status, code, data) = match self {
            Self::InvalidEmail => (S::UNPROCESSABLE_ENTITY, "INVALID_EMAIL", None),
            Self::WeakPassword => (S::UNPROCESSABLE_ENTITY, "WEAK_PASSWORD", None),
            Self::InvalidUsername => (S::UNPROCESSABLE_ENTITY, "INVALID_USERNAME", None),
            Self::InvalidProfile => (S::UNPROCESSABLE_ENTITY, "INVALID_PROFILE", None),
            Self::EmailTaken { email } => (
                S::CONFLICT,
                "EMAIL_ALREADY_EXISTS",
                Some(ErrorData::Email { email }),
            ),
            Self::UsernameTaken { username } => (
                S::CONFLICT,
                "USERNAME_ALREADY_EXISTS",
                Some(ErrorData::Username { username }),
            ),
            Self::Initialized => (S::CONFLICT, "ADMIN_ALREADY_INITIALIZED", None),
            Self::UserNotFound => (S::NOT_FOUND, "USER_NOT_FOUND", None),
            Self::InvalidCredentials => (S::UNAUTHORIZED, "INVALID_CREDENTIALS", None),
            Self::Unauthorized => (S::UNAUTHORIZED, "UNAUTHORIZED", None),
            Self::Forbidden => (S::FORBIDDEN, "FORBIDDEN", None),
            Self::InvalidPagination => (S::BAD_REQUEST, "INVALID_PAGINATION", None),
            Self::Unexpected(err) => {
                tracing::error!(%err,"Request failed");
                (S::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", None)
            }
        };
        reject_with_data(status, code, message, data)
    }
}
