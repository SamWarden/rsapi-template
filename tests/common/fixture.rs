use super::Client;
use froodi::async_impl::Container;
use libtest_mimic::Trial;
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use std::{env, sync::Arc, time::Duration};
use tokio::runtime::Handle;
use url::Url;
use user_service::{
    config::Config,
    di,
    infra::{db::DatabaseConfig, jwt_manager::JwtConfig},
    presentation::api::HttpConfig,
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
        let template = fixture.create(&fixture.template, "template0").await;
        let db = template.connect().await.unwrap();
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
                let config = Config {
                    database: fixture.create(&name, &fixture.template).await,
                    log_filter: "info".parse().unwrap(),
                    http: HttpConfig {
                        addr: "127.0.0.1:0".parse().unwrap(),
                        secure_cookies: true,
                    },
                    jwt: JwtConfig::new(
                        Uuid::new_v4().to_string().into(),
                        Duration::from_secs(5400),
                        Duration::from_secs(86400),
                    )
                    .unwrap(),
                };
                let container = di::init(config).await.unwrap();
                // Await the test task before propagating a panic so cleanup still runs.
                let result = tokio::spawn(test(container.clone())).await;
                container.close().await;
                fixture.drop_db(&name).await;
                if let Err(err) = result {
                    std::panic::resume_unwind(err.into_panic());
                }
                Ok(())
            })
        })
    }

    async fn create(&self, name: &str, source: &str) -> DatabaseConfig {
        self.admin
            .execute_unprepared(&format!("CREATE DATABASE {name} TEMPLATE {source}"))
            .await
            .unwrap();
        let mut url = self.url.clone();
        url.set_path(name);
        DatabaseConfig::new(url).unwrap()
    }

    async fn drop_db(&self, name: &str) {
        self.admin
            .execute_unprepared(&format!("DROP DATABASE {name} WITH (FORCE)"))
            .await
            .unwrap();
    }
}
