use crate::infra::db::SeaOrmUserReader;
use crate::presentation::api::errors::{ApiError, reject};
use axum::{Json, Router, http::StatusCode, routing::get};
use froodi::Inject;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Health {
    status: &'static str,
}

pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
}

#[utoipa::path(get,path="/health",tag="health",responses((status=200,body=Health)))]
pub async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

#[utoipa::path(get,path="/ready",tag="health",responses((status=200,body=Health),(status=503,body=ApiError)))]
pub async fn ready(Inject(users): Inject<SeaOrmUserReader>) -> axum::response::Response {
    use axum::response::IntoResponse;
    match users.check_ready().await {
        Ok(_) => health().await.into_response(),
        Err(_) => reject(
            StatusCode::SERVICE_UNAVAILABLE,
            "NOT_READY",
            "Database unavailable",
        ),
    }
}
