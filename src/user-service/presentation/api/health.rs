use super::errors::{ApiError, reject};
use axum::{Json, http::StatusCode};
use froodi::Inject;
use sea_orm::{ConnectionTrait, DatabaseConnection};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub(super) struct Health {
    status: &'static str,
}

#[utoipa::path(get,path="/health",tag="health",responses((status=200,body=Health)))]
pub(super) async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

#[utoipa::path(get,path="/ready",tag="health",responses((status=200,body=Health),(status=503,body=ApiError)))]
pub(super) async fn ready(Inject(db): Inject<DatabaseConnection>) -> axum::response::Response {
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
