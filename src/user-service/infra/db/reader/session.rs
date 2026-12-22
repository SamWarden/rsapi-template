use crate::{
    application::{access_control::Principal, auth::Identity},
    domain::errors::{Error, Result},
    infra::db::ReadConnection,
    interface::reader::session::SessionReader,
};
use async_trait::async_trait;
use sea_orm::{ConnectionTrait, raw_sql};
use std::sync::Arc;

pub struct SeaOrmSessionReader {
    pub db: Arc<ReadConnection>,
}

#[async_trait]
impl SessionReader for SeaOrmSessionReader {
    async fn authenticate(&self, identity: Identity) -> Result<Principal> {
        let row = self
            .db
            .query_one_raw(raw_sql!(
                Postgres,
                "SELECT EXISTS(SELECT 1 FROM admins a WHERE a.user_id = u.id) AS is_admin
                 FROM sessions s JOIN users u ON u.id = s.user_id
                 WHERE s.id = {identity.session_id} AND u.id = {identity.user_id}
                   AND u.status = 'active' AND s.expires_at > now()"
            ))
            .await?
            .ok_or(Error::Unauthorized)?;
        Ok(Principal {
            identity,
            is_admin: row.try_get("", "is_admin")?,
        })
    }
}
