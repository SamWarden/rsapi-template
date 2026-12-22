use crate::{
    application::{
        admin::{
            command::initialize::{InitializeHandler, InitializedAdmin},
            query::{
                get_admins::ListAdminsHandler,
                initialized::{Initialized, InitializedHandler},
            },
        },
        user::dto::{Filters, Page, Registration},
    },
    domain::errors::Result,
    interface::handler::{CommandHandler, QueryHandler},
    presentation::api::{
        errors::ApiError,
        extractors::{Json as Body, Query},
    },
};
use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use froodi::InjectTransient;

pub fn router() -> Router {
    Router::new()
        .route("/admins/initialized", get(initialized))
        .route("/admins/initialize", post(initialize))
        .route("/admins", get(admins))
}

/// Check whether the first administrator exists.
#[utoipa::path(get,path="/admins/initialized",tag="admins",responses((status=200,body=Initialized)))]
pub async fn initialized(
    InjectTransient(handler): InjectTransient<InitializedHandler>,
) -> Result<Json<Initialized>> {
    handler.handle(()).await.map(Json)
}

/// Create the first administrator once. Sign in separately.
#[utoipa::path(post,path="/admins/initialize",tag="admins",request_body=Registration,
    responses((status=201,body=InitializedAdmin),(status=409,body=ApiError),(status=422,body=ApiError)))]
pub async fn initialize(
    InjectTransient(handler): InjectTransient<InitializeHandler>,
    Body { value: input }: Body<Registration>,
) -> Result<(StatusCode, Json<InitializedAdmin>)> {
    Ok((StatusCode::CREATED, Json(handler.handle(input).await?)))
}

/// List administrators (admin only).
#[utoipa::path(get,path="/admins",tag="admins",params(Filters),security(("access_token"=[])),
    responses((status=200,body=Page),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError)))]
pub async fn admins(
    InjectTransient(handler): InjectTransient<ListAdminsHandler>,
    Query { value: filters }: Query<Filters>,
) -> Result<Json<Page>> {
    handler.handle(filters).await.map(Json)
}
