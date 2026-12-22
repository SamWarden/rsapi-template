use super::{
    auth::access,
    errors::ApiError,
    extractors::{Json as Body, Path, Query},
    profile_update::ProfileUpdateRequest,
};
use crate::application::user::dto::Registration;
use crate::{
    application::{
        admin::{
            command::initialize::{InitializeHandler, InitializedAdmin},
            query::initialized::{Initialized, InitializedHandler},
        },
        user::{
            command::{
                set_status::{SetStatus, SetStatusHandler},
                update_user::{UpdateUser, UpdateUserHandler},
            },
            dto::{Filters, Page},
            query::{
                get_user::{GetUser, GetUserHandler},
                get_users::{ListUsers, ListUsersHandler},
            },
        },
    },
    domain::{
        errors::Result,
        user::{Status, User},
    },
    interface::handler::{CommandHandler, QueryHandler},
};
use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use axum_extra::extract::CookieJar;
use froodi::InjectTransient;
use uuid::Uuid;

pub fn router() -> Router {
    Router::new()
        .route("/admins/initialized", get(initialized))
        .route("/admins/initialize", post(initialize))
        .route("/admins", get(admins))
        .route("/users", get(users))
        .route("/users/me", get(me).put(update_me))
        .route("/users/{id}", get(user).put(update_user))
        .route("/users/{id}/activate", post(activate))
        .route("/users/{id}/deactivate", post(deactivate))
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
    InjectTransient(handler): InjectTransient<ListUsersHandler>,
    jar: CookieJar,
    Query { value: filters }: Query<Filters>,
) -> Result<Json<Page>> {
    handler
        .handle((
            access(&jar),
            ListUsers {
                admins_only: true,
                filters,
            },
        ))
        .await
        .map(Json)
}

/// List users (admin only).
#[utoipa::path(get,path="/users",tag="users",params(Filters),security(("access_token"=[])),
    responses((status=200,body=Page),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError)))]
pub async fn users(
    InjectTransient(handler): InjectTransient<ListUsersHandler>,
    jar: CookieJar,
    Query { value: filters }: Query<Filters>,
) -> Result<Json<Page>> {
    handler
        .handle((
            access(&jar),
            ListUsers {
                admins_only: false,
                filters,
            },
        ))
        .await
        .map(Json)
}

/// Read your profile.
#[utoipa::path(get,path="/users/me",tag="users",security(("access_token"=[])),
    responses((status=200,body=User),(status=401,body=ApiError)))]
pub async fn me(
    InjectTransient(handler): InjectTransient<GetUserHandler>,
    jar: CookieJar,
) -> Result<Json<User>> {
    handler
        .handle((access(&jar), GetUser { target: None }))
        .await
        .map(Json)
}

/// Update your profile.
#[utoipa::path(put,path="/users/me",tag="users",request_body=ProfileUpdateRequest,security(("access_token"=[])),
    responses((status=200,body=User),(status=401,body=ApiError),(status=409,body=ApiError),(status=422,body=ApiError)))]
pub async fn update_me(
    InjectTransient(handler): InjectTransient<UpdateUserHandler>,
    jar: CookieJar,
    Body { value: input }: Body<ProfileUpdateRequest>,
) -> Result<Json<User>> {
    handler
        .handle((
            access(&jar),
            UpdateUser {
                target: None,
                profile: input.into(),
            },
        ))
        .await
        .map(Json)
}

/// Read a user profile (admin only).
#[utoipa::path(get,path="/users/{id}",tag="users",params(("id"=Uuid,Path,description="User ID")),security(("access_token"=[])),
    responses((status=200,body=User),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError)))]
pub async fn user(
    InjectTransient(handler): InjectTransient<GetUserHandler>,
    jar: CookieJar,
    Path { value: id }: Path<Uuid>,
) -> Result<Json<User>> {
    handler
        .handle((access(&jar), GetUser { target: Some(id) }))
        .await
        .map(Json)
}

/// Update a user profile (admin only).
#[utoipa::path(put,path="/users/{id}",tag="users",params(("id"=Uuid,Path,description="User ID")),request_body=ProfileUpdateRequest,security(("access_token"=[])),
    responses((status=200,body=User),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError),(status=409,body=ApiError),(status=422,body=ApiError)))]
pub async fn update_user(
    InjectTransient(handler): InjectTransient<UpdateUserHandler>,
    jar: CookieJar,
    Path { value: id }: Path<Uuid>,
    Body { value: input }: Body<ProfileUpdateRequest>,
) -> Result<Json<User>> {
    handler
        .handle((
            access(&jar),
            UpdateUser {
                target: Some(id),
                profile: input.into(),
            },
        ))
        .await
        .map(Json)
}

/// Allow sign-in again (admin only).
#[utoipa::path(post,path="/users/{id}/activate",tag="users",params(("id"=Uuid,Path,description="User ID")),security(("access_token"=[])),
    responses((status=204,description="Status changed"),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError)))]
pub async fn activate(
    InjectTransient(handler): InjectTransient<SetStatusHandler>,
    jar: CookieJar,
    Path { value: id }: Path<Uuid>,
) -> Result<StatusCode> {
    handler
        .handle((
            access(&jar),
            SetStatus {
                user_id: id,
                status: Status::Active,
            },
        ))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Disable sign-in and revoke all sessions (admin only).
#[utoipa::path(post,path="/users/{id}/deactivate",tag="users",params(("id"=Uuid,Path,description="User ID")),security(("access_token"=[])),
    responses((status=204,description="Status changed"),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError)))]
pub async fn deactivate(
    InjectTransient(handler): InjectTransient<SetStatusHandler>,
    jar: CookieJar,
    Path { value: id }: Path<Uuid>,
) -> Result<StatusCode> {
    handler
        .handle((
            access(&jar),
            SetStatus {
                user_id: id,
                status: Status::Inactive,
            },
        ))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
