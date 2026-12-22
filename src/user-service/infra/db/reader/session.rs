use crate::{
    application::{access_control::Principal, auth::Identity},
    domain::{
        errors::{Error, Result},
        user::Status,
    },
    infra::db::{
        ReadConnection,
        converters::user::status,
        schema::{admin, session, user},
    },
    interface::reader::session::SessionReader,
};
use async_trait::async_trait;
use sea_orm::{ColumnTrait, EntityTrait, JoinType, QueryFilter, QuerySelect, RelationTrait};
use std::sync::Arc;

pub struct SeaOrmSessionReader {
    pub db: Arc<ReadConnection>,
}

#[async_trait]
impl SessionReader for SeaOrmSessionReader {
    async fn authenticate(&self, identity: Identity) -> Result<Principal> {
        let is_admin = user::Entity::find_by_id(identity.user_id)
            .join_rev(JoinType::InnerJoin, session::Relation::User.def())
            .join_rev(JoinType::LeftJoin, admin::Relation::User.def())
            .filter(user::Column::Status.eq(status(Status::Active)))
            .filter(session::Column::Id.eq(identity.session_id))
            .filter(session::unexpired())
            .select_only()
            .expr(admin::Column::UserId.is_not_null())
            .into_tuple::<bool>()
            .one(self.db.as_ref())
            .await?
            .ok_or(Error::Unauthorized)?;
        Ok(Principal { identity, is_admin })
    }
}
