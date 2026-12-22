use super::Client;
use envconfig::Envconfig;
use froodi::async_impl::Container;
use libtest_mimic::Trial;
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use std::{env, sync::Arc};
use tokio::runtime::Handle;
use url::Url;
use user_service::{
    di,
    infra::jwt_manager::{HmacJwtManager, JwtConfig},
    presentation::api,
};
use uuid::Uuid;

pub struct Fixture {
    url: Url,
    admin: DatabaseConnection,
    template: String,
}

impl Fixture {
    pub async fn new() -> Arc<Self> {
        let url: Url = env::var("TEST_DATABASE_URL")
            .expect("Set TEST_DATABASE_URL or run just test")
            .parse()
            .unwrap();
        let admin = Database::connect(url.as_str()).await.unwrap();
        let version: String = admin
            .query_one_raw(sea_orm::raw_sql!(Postgres, "SHOW server_version_num"))
            .await
            .unwrap()
            .unwrap()
            .try_get_by_index(0)
            .unwrap();
        assert_eq!(
            version.parse::<u32>().unwrap() / 10000,
            18,
            "PostgreSQL 18 required"
        );
        let template = format!("template_{}", Uuid::new_v4().simple());
        let fixture = Arc::new(Self {
            url,
            admin,
            template,
        });
        let db = fixture.create(&fixture.template, "template0").await;
        Migrator::up(&db, None).await.unwrap();
        db.close().await.unwrap();
        fixture
    }

    pub async fn finish(&self) {
        self.drop_db(&self.template).await;
        self.admin.close_by_ref().await.unwrap();
    }

    pub fn case<F, Fut>(self: &Arc<Self>, name: &str, test: F) -> Trial
    where
        F: FnOnce(Client) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.container_case(name, move |container| test(Client::new(container)))
    }

    pub fn container_case<F, Fut>(self: &Arc<Self>, name: &str, test: F) -> Trial
    where
        F: FnOnce(Container) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let fixture = self.clone();
        let runtime = Handle::current();
        Trial::test(name, move || {
            runtime.block_on(async move {
                let name = format!("case_{}", Uuid::new_v4().simple());
                let db = fixture.create(&name, &fixture.template).await;
                let vars = [
                    ("JWT_SECRET".into(), Uuid::new_v4().to_string()),
                    ("JWT_ACCESS_TTL".into(), "1h 30m".into()),
                    ("JWT_REFRESH_TTL".into(), "24h".into()),
                ]
                .into();
                let http = api::HttpConfig::init_from_hashmap(&vars).unwrap();
                let jwt =
                    HmacJwtManager::new(JwtConfig::init_from_hashmap(&vars).unwrap()).unwrap();
                let container = di::init(db.clone(), http, jwt).await.unwrap();
                // Await the test task before propagating a panic so cleanup still runs.
                let result = tokio::spawn(test(container.clone())).await;
                container.close().await;
                db.close().await.unwrap();
                fixture.drop_db(&name).await;
                if let Err(err) = result {
                    std::panic::resume_unwind(err.into_panic());
                }
                Ok(())
            })
        })
    }

    async fn create(&self, name: &str, source: &str) -> DatabaseConnection {
        self.admin
            .execute_unprepared(&format!("CREATE DATABASE {name} TEMPLATE {source}"))
            .await
            .unwrap();
        let mut url = self.url.clone();
        url.set_path(name);
        Database::connect(url.as_str()).await.unwrap()
    }

    async fn drop_db(&self, name: &str) {
        self.admin
            .execute_unprepared(&format!("DROP DATABASE {name} WITH (FORCE)"))
            .await
            .unwrap();
    }
}
