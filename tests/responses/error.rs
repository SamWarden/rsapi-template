use crate::dto::ErrorCode;
use serde_json::{Value, json};

pub fn username_already_exists(username: &str) -> Value {
    json!({
        "code": ErrorCode::UsernameAlreadyExists,
        "message": "Username already registered",
        "data": {"username": username},
    })
}

pub fn email_already_exists(email: &str) -> Value {
    json!({
        "code": ErrorCode::EmailAlreadyExists,
        "message": "Email already registered",
        "data": {"email": email},
    })
}
