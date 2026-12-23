use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    AdminAlreadyInitialized,
    EmailAlreadyExists,
    Forbidden,
    InternalError,
    InvalidBody,
    InvalidCredentials,
    InvalidEmail,
    InvalidPagination,
    InvalidPath,
    InvalidProfile,
    InvalidQuery,
    InvalidUsername,
    Unauthorized,
    UsernameAlreadyExists,
    UserNotFound,
    WeakPassword,
}
