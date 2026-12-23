use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid email address")]
    InvalidEmail,
    #[error("Password must contain at least 10 characters")]
    WeakPassword,
    #[error("Username must contain at least five ASCII letters, digits or underscores")]
    InvalidUsername,
    #[error("Names cannot be blank")]
    InvalidProfile,
    #[error("Email already registered")]
    EmailTaken { email: String },
    #[error("Username already registered")]
    UsernameTaken { username: String },
    #[error("An administrator already exists")]
    Initialized,
    #[error("User not found")]
    UserNotFound,
    #[error("Invalid email or password")]
    InvalidCredentials,
    #[error("Authentication required or session expired")]
    Unauthorized,
    #[error("Access denied")]
    Forbidden,
    #[error("Limit must be 1 to 100 and offset must fit in a signed 64-bit integer")]
    InvalidPagination,
    #[error("Internal server error")]
    Unexpected(#[from] anyhow::Error),
}
