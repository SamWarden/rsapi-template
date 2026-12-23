use super::controllers::{admins, auth, health, users};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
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
    modifiers(&Cookies),
)]
pub struct ApiDoc;

pub fn openapi_yaml() -> String {
    serde_yaml::to_string(&ApiDoc::openapi()).expect("serialize OpenAPI")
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
