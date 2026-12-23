use froodi::async_impl::Container;
use std::sync::Arc;
use user_service::{
    domain::admin::AdminService,
    infra::db::{SeaOrmAdminReader, SeaOrmUserReader, Users, tx_manager::SeaOrmTxManager},
    interface::tx_manager::TxManager,
};

pub struct DbRequest {
    pub tx: Arc<dyn TxManager>,
    pub admins: Arc<AdminService>,
    pub admin_reader: Arc<SeaOrmAdminReader>,
    pub reader: Arc<SeaOrmUserReader>,
    pub users: Arc<Users>,
    scope: Container,
}

impl DbRequest {
    pub async fn new(app: &Container) -> Self {
        let scope = app.clone().enter_build().unwrap();
        Self {
            tx: scope.get::<SeaOrmTxManager>().await.unwrap(),
            admins: scope.get().await.unwrap(),
            admin_reader: scope.get().await.unwrap(),
            reader: scope.get().await.unwrap(),
            users: scope.get().await.unwrap(),
            scope,
        }
    }

    pub async fn close(self) {
        self.scope.close().await;
    }
}
