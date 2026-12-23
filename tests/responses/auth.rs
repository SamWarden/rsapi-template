use crate::{checkers::types::UUID, dto::Auth};
use serde_json::{Value, json};

pub fn created_admin_response() -> Value {
    json!({"user_id": UUID})
}

pub fn session_response() -> Value {
    json!({"user_id": UUID, "session_id": UUID})
}

pub fn refreshed_session_response(auth: &Auth) -> Value {
    json!({"user_id": auth.id, "session_id": auth.session_id})
}
