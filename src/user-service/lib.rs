pub mod application;
pub mod config;
pub mod di;
pub mod domain;
pub mod infra;
pub mod presentation;

pub fn openapi_yaml() -> String {
    use utoipa::OpenApi;
    serde_yaml::to_string(&presentation::api::ApiDoc::openapi()).expect("serialize OpenAPI")
}
