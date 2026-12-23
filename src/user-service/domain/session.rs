use time::OffsetDateTime;
use uuid::Uuid;

pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub refresh_hash: Vec<u8>,
    pub expires_at: OffsetDateTime,
}
