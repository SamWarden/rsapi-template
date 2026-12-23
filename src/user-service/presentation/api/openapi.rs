use super::controllers::{admins, auth, health, users};
use axum::http::StatusCode;
use utoipa::{
    Modify, OpenApi,
    openapi::{
        RefOr,
        security::{ApiKey, ApiKeyValue, SecurityScheme},
    },
};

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
        admins::initialize,
        admins::initialized,
        admins::admins,
        users::create_user,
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
    paths(health::health, health::ready),
    nest((path="/api/v1",api=V1)),
    modifiers(&Cookies, &ResponseDescriptions),
)]
pub struct ApiDoc;

pub fn openapi_yaml() -> String {
    ApiDoc::openapi().to_yaml().expect("serialize OpenAPI")
}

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

// OpenAPI 3.1 requires a description, and utoipa 6 omits empty strings.
struct ResponseDescriptions;

impl Modify for ResponseDescriptions {
    fn modify(&self, doc: &mut utoipa::openapi::OpenApi) {
        for path in doc.paths.paths.values_mut() {
            let operations = [
                &mut path.get,
                &mut path.put,
                &mut path.post,
                &mut path.delete,
                &mut path.options,
                &mut path.head,
                &mut path.patch,
                &mut path.trace,
            ];
            for operation in operations.into_iter().flatten() {
                for (status, response) in &mut operation.responses.responses {
                    if let RefOr::T(response) = response
                        && response.description.is_empty()
                        && let Ok(code) = status.parse::<StatusCode>()
                        && let Some(reason) = code.canonical_reason()
                    {
                        response.description = reason.to_owned();
                    }
                }
            }
        }
    }
}
