use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Serialize)]
pub struct UserData {
    pub email: String,
    pub password: String,
    pub username: String,
    pub first_name: String,
    pub last_name: Option<String>,
}

pub struct Auth {
    pub id: Uuid,
    pub session_id: Uuid,
    pub access: String,
    pub refresh: String,
    pub data: UserData,
}

impl UserData {
    pub fn credentials(&self) -> Value {
        json!({"email": self.email, "password": self.password})
    }
}

impl Auth {
    pub fn path(&self) -> String {
        format!("/api/v1/users/{}", self.id)
    }
}
