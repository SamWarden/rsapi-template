mod auth;
mod errors;
mod extractors;
mod profile_update;
mod users;

use axum::{Json, Router, extract::DefaultBodyLimit, http::StatusCode, routing::get};
use envconfig::Envconfig;
use errors::{ApiError, reject};
use froodi::{Inject, async_impl::Container};
use sea_orm::{ConnectionTrait, DatabaseConnection};
use serde::Serialize;
use tower_http::trace::TraceLayer;
use utoipa::{
    Modify, OpenApi, ToSchema,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
};
use utoipa_rapidoc::RapiDoc;

#[derive(Clone, Envconfig)]
pub struct HttpConfig {
    #[envconfig(from = "SERVER_ADDR", default = "0.0.0.0:8080")]
    pub addr: std::net::SocketAddr,
    #[envconfig(from = "SECURE_COOKIES", default = "true")]
    pub secure_cookies: bool,
}

#[derive(OpenApi)]
#[openapi(
    info(title = "user-service"),
    components(schemas(
        crate::application::user::dto::Order,
        crate::application::user::dto::SortBy
    )),
    paths(
        auth::signup,
        auth::login,
        auth::refresh,
        auth::logout,
        users::initialize,
        users::initialized,
        users::admins,
        users::users,
        users::me,
        users::update_me,
        users::user,
        users::update_user,
        users::activate,
        users::deactivate
    )
)]
struct V1;

#[derive(OpenApi)]
#[openapi(
    info(title="user-service"),
    paths(health,ready),
    nest((path="/api/v1",api=V1)),
    modifiers(&Cookies),
)]
pub struct ApiDoc;

struct Cookies;

impl Modify for Cookies {
    fn modify(&self, doc: &mut utoipa::openapi::OpenApi) {
        let components = doc.components.get_or_insert_default();
        for name in ["access_token", "refresh_token"] {
            components.add_security_scheme(
                name,
                SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new(name))),
            );
        }
    }
}

#[derive(Serialize, ToSchema)]
struct Health {
    status: &'static str,
}

#[utoipa::path(get,path="/health",tag="health",responses((status=200,body=Health)))]
async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

#[utoipa::path(get,path="/ready",tag="health",responses((status=200,body=Health),(status=503,body=ApiError)))]
async fn ready(Inject(db): Inject<DatabaseConnection>) -> axum::response::Response {
    use axum::response::IntoResponse;
    match db.execute_unprepared("SELECT 1 FROM users LIMIT 1").await {
        Ok(_) => health().await.into_response(),
        Err(_) => reject(
            StatusCode::SERVICE_UNAVAILABLE,
            "NOT_READY",
            "Database unavailable",
        ),
    }
}

pub fn router(container: Container) -> Router {
    let v1 = auth::router().merge(users::router());
    let router = Router::new()
        .nest("/api/v1", v1)
        .route("/health", get(health))
        .route("/ready", get(ready))
        .merge(RapiDoc::with_openapi("/api-docs/openapi.json", ApiDoc::openapi()).path("/docs"))
        .fallback(async || reject(StatusCode::NOT_FOUND, "NOT_FOUND", "Route not found"))
        .method_not_allowed_fallback(async || {
            reject(
                StatusCode::METHOD_NOT_ALLOWED,
                "METHOD_NOT_ALLOWED",
                "Method not allowed",
            )
        })
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(TraceLayer::new_for_http());
    froodi::axum::setup_async_default(router, container)
}
