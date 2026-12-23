use crate::{
    application::auth::Identity,
    domain::{errors::Result, user::Status},
    infra::db::{
        ReadConnection,
        converters::user::status,
        schema::{admin, session, user},
    },
    interface::{
        clock::Clock,
        gateway::user::{UserAccess, UserGateway},
    },
};
use async_trait::async_trait;
use sea_orm::{ColumnTrait, EntityTrait, JoinType, QueryFilter, QuerySelect, RelationTrait};
use std::sync::Arc;

pub struct SeaOrmUserGateway {
    pub clock: Arc<dyn Clock>,
    pub db: Arc<ReadConnection>,
}

#[async_trait]
impl UserGateway for SeaOrmUserGateway {
    async fn get_access(&self, identity: Identity) -> Result<Option<UserAccess>> {
        let is_admin = user::Entity::find_by_id(identity.user_id)
            .join_rev(JoinType::InnerJoin, session::Relation::User.def())
            .join_rev(JoinType::LeftJoin, admin::Relation::User.def())
            .filter(user::Column::Status.eq(status(Status::Active)))
            .filter(session::Column::Id.eq(identity.session_id))
            .filter(session::unexpired(self.clock.now()))
            .select_only()
            .expr(admin::Column::UserId.is_not_null())
            .into_tuple::<bool>()
            .one(self.db.as_ref())
            .await?;
        Ok(is_admin.map(|is_admin| UserAccess { is_admin }))
    }
}
