use super::{
    ApiDoc, auth,
    errors::reject,
    health::{health, ready},
    users,
};
use axum::{Router, extract::DefaultBodyLimit, http::StatusCode, routing::get};
use froodi::async_impl::Container;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_rapidoc::RapiDoc;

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
