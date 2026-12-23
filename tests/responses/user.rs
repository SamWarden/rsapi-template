use crate::{checkers::types::DATE_TIME, dto::Auth};
use serde_json::{Value, json};

pub fn user_response(user: &Auth) -> Value {
    json!({
        "id": user.id,
        "email": user.data.email,
        "username": user.data.username,
        "first_name": user.data.first_name,
        "last_name": user.data.last_name,
        "status": "active",
        "created_at": DATE_TIME,
        "updated_at": DATE_TIME,
    })
}

pub fn page_response(data: Vec<Value>, total: u64, limit: u64, offset: u64) -> Value {
    json!({"data": data, "pagination": {"total": total, "limit": limit, "offset": offset}})
}
