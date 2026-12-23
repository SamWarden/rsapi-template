use crate::{
    application::user::{
        command::{
            activate_user::{ActivateUser, ActivateUserHandler},
            create_user::{CreateUserHandler, CreatedUser},
            deactivate_user::{DeactivateUser, DeactivateUserHandler},
            update_user::{UpdateUser, UpdateUserHandler},
            update_user_me::UpdateUserMeHandler,
        },
        dto::{Filters, Page, Registration},
        query::{
            get_user::{GetUser, GetUserHandler},
            get_user_me::{GetUserMe, GetUserMeHandler},
            get_users::ListUsersHandler,
        },
    },
    domain::{errors::Result, user::User},
    interface::handler::{CommandHandler, QueryHandler},
    presentation::api::{
        errors::ApiError,
        extractors::{Json as Body, Path, Query},
        profile_update::ProfileUpdateRequest,
    },
};
use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use froodi::InjectTransient;
use uuid::Uuid;

pub fn router() -> Router {
    Router::new()
        .route("/users", get(users).post(create_user))
        .route("/users/me", get(me).put(update_me))
        .route("/users/{id}", get(user).put(update_user))
        .route("/users/{id}/activate", post(activate))
        .route("/users/{id}/deactivate", post(deactivate))
}

/// Create a user without opening a session (admin only).
#[utoipa::path(post,path="/users",tag="users",request_body=Registration,security(("access_token"=[])),
    responses((status=201,body=CreatedUser),(status=401,body=ApiError),(status=403,body=ApiError),
    (status=409,body=ApiError),(status=422,body=ApiError)))]
pub async fn create_user(
    InjectTransient(handler): InjectTransient<CreateUserHandler>,
    Body { value: input }: Body<Registration>,
) -> Result<(StatusCode, Json<CreatedUser>)> {
    Ok((StatusCode::CREATED, Json(handler.handle(input).await?)))
}

/// List users (admin only).
#[utoipa::path(get,path="/users",tag="users",params(Filters),security(("access_token"=[])),
    responses((status=200,body=Page),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError)))]
pub async fn users(
    InjectTransient(handler): InjectTransient<ListUsersHandler>,
    Query { value: filters }: Query<Filters>,
) -> Result<Json<Page>> {
    handler.handle(filters).await.map(Json)
}

/// Read your profile.
#[utoipa::path(get,path="/users/me",tag="users",security(("access_token"=[])),
    responses((status=200,body=User),(status=401,body=ApiError)))]
pub async fn me(InjectTransient(handler): InjectTransient<GetUserMeHandler>) -> Result<Json<User>> {
    handler.handle(GetUserMe).await.map(Json)
}

/// Update your profile.
#[utoipa::path(put,path="/users/me",tag="users",request_body=ProfileUpdateRequest,security(("access_token"=[])),
    responses((status=200,body=User),(status=401,body=ApiError),(status=409,body=ApiError),(status=422,body=ApiError)))]
pub async fn update_me(
    InjectTransient(handler): InjectTransient<UpdateUserMeHandler>,
    Body { value: input }: Body<ProfileUpdateRequest>,
) -> Result<Json<User>> {
    handler.handle(input.into()).await.map(Json)
}

/// Read a user profile (admin only).
#[utoipa::path(get,path="/users/{id}",tag="users",params(("id"=Uuid,Path,description="User ID")),security(("access_token"=[])),
    responses((status=200,body=User),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError)))]
pub async fn user(
    InjectTransient(handler): InjectTransient<GetUserHandler>,
    Path { value: id }: Path<Uuid>,
) -> Result<Json<User>> {
    handler.handle(GetUser { user_id: id }).await.map(Json)
}

/// Update your own profile or, as an administrator, any profile.
#[utoipa::path(put,path="/users/{id}",tag="users",params(("id"=Uuid,Path,description="User ID")),request_body=ProfileUpdateRequest,security(("access_token"=[])),
    responses((status=200,body=User),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError),(status=409,body=ApiError),(status=422,body=ApiError)))]
pub async fn update_user(
    InjectTransient(handler): InjectTransient<UpdateUserHandler>,
    Path { value: id }: Path<Uuid>,
    Body { value: input }: Body<ProfileUpdateRequest>,
) -> Result<Json<User>> {
    handler
        .handle(UpdateUser {
            user_id: id,
            profile: input.into(),
        })
        .await
        .map(Json)
}

/// Allow sign-in again (admin only).
#[utoipa::path(post,path="/users/{id}/activate",tag="users",params(("id"=Uuid,Path,description="User ID")),security(("access_token"=[])),
    responses((status=204,description="Status changed"),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError)))]
pub async fn activate(
    InjectTransient(handler): InjectTransient<ActivateUserHandler>,
    Path { value: id }: Path<Uuid>,
) -> Result<StatusCode> {
    handler.handle(ActivateUser { user_id: id }).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Disable sign-in and revoke all sessions (admin only).
#[utoipa::path(post,path="/users/{id}/deactivate",tag="users",params(("id"=Uuid,Path,description="User ID")),security(("access_token"=[])),
    responses((status=204,description="Status changed"),(status=400,body=ApiError),(status=401,body=ApiError),(status=403,body=ApiError),(status=404,body=ApiError)))]
pub async fn deactivate(
    InjectTransient(handler): InjectTransient<DeactivateUserHandler>,
    Path { value: id }: Path<Uuid>,
) -> Result<StatusCode> {
    handler.handle(DeactivateUser { user_id: id }).await?;
    Ok(StatusCode::NO_CONTENT)
}
