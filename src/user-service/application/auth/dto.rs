use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema, Copy, Clone)]
pub struct Identity {
    pub user_id: Uuid,
    pub session_id: Uuid,
}

pub struct AuthResult {
    pub identity: Identity,
    pub access_token: String,
    pub refresh_token: String,
    pub access_ttl: time::Duration,
    pub refresh_ttl: time::Duration,
}
