use super::{HttpConfig, errors::ApiError, extractors::Json as Body};
use crate::application::user::dto::Registration;
use crate::{
    application::{
        auth::{
            AuthResult, Identity,
            command::{
                login::{Login, LoginHandler},
                logout::LogoutHandler,
                refresh::RefreshHandler,
            },
        },
        user::command::create_user::CreateUserHandler,
    },
    domain::errors::Result,
    interface::handler::CommandHandler,
};
use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use froodi::{Inject, InjectTransient};
use secrecy::SecretString;
use time::Duration;

type LoginResponse = (StatusCode, CookieJar, Json<Identity>);

pub fn router() -> Router {
    Router::new()
        .route("/auth/email/signup", post(signup))
        .route("/auth/email/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
}

pub(crate) fn access_token(headers: &HeaderMap) -> Option<SecretString> {
    CookieJar::from_headers(headers)
        .get("access_token")
        .map(Cookie::value)
        .filter(|value| !value.is_empty())
        .map(SecretString::from)
}

/// Register and set both HttpOnly cookies.
#[utoipa::path(post,path="/auth/email/signup",tag="auth",request_body=Registration,
    responses((status=201,body=Identity,headers(("Set-Cookie"=String,description="Access and refresh cookies"))),
    (status=409,body=ApiError),(status=422,body=ApiError)))]
pub async fn signup(
    InjectTransient(handler): InjectTransient<CreateUserHandler>,
    Inject(cfg): Inject<HttpConfig>,
    Body { value: input }: Body<Registration>,
) -> Result<LoginResponse> {
    Ok(signed_in(
        &cfg,
        handler.handle(input).await?,
        StatusCode::CREATED,
    ))
}

/// Sign in with email and password.
#[utoipa::path(post,path="/auth/email/login",tag="auth",request_body=Login,
    responses((status=200,body=Identity,headers(("Set-Cookie"=String,description="Access and refresh cookies"))),
    (status=401,body=ApiError),(status=403,body=ApiError),(status=422,body=ApiError)))]
pub async fn login(
    InjectTransient(handler): InjectTransient<LoginHandler>,
    Inject(cfg): Inject<HttpConfig>,
    Body { value: input }: Body<Login>,
) -> Result<LoginResponse> {
    Ok(signed_in(
        &cfg,
        handler.handle(input).await?,
        StatusCode::OK,
    ))
}

/// Rotate both cookies. The previous refresh token expires immediately.
#[utoipa::path(post,path="/auth/refresh",tag="auth",security(("refresh_token"=[])),
    responses((status=200,body=Identity,headers(("Set-Cookie"=String,description="Replacement cookies"))),
    (status=401,body=ApiError),(status=403,body=ApiError)))]
pub async fn refresh(
    InjectTransient(handler): InjectTransient<RefreshHandler>,
    Inject(cfg): Inject<HttpConfig>,
    jar: CookieJar,
) -> Result<LoginResponse> {
    let token = jar
        .get("refresh_token")
        .map(Cookie::value)
        .unwrap_or_default();
    Ok(signed_in(
        &cfg,
        handler.handle(token).await?,
        StatusCode::OK,
    ))
}

/// Revoke this session and clear both cookies.
#[utoipa::path(post,path="/auth/logout",tag="auth",security(("access_token"=[])),
    responses((status=204,description="Signed out"),(status=401,body=ApiError)))]
pub async fn logout(
    InjectTransient(handler): InjectTransient<LogoutHandler>,
    Inject(cfg): Inject<HttpConfig>,
) -> Result<(StatusCode, CookieJar)> {
    handler.handle(()).await?;
    Ok((StatusCode::NO_CONTENT, cookies(&cfg, None)))
}

fn cookies(cfg: &HttpConfig, tokens: Option<AuthResult>) -> CookieJar {
    let (access, refresh, access_ttl, refresh_ttl) = match tokens {
        Some(pair) => (
            pair.access_token,
            pair.refresh_token,
            pair.access_ttl,
            pair.refresh_ttl,
        ),
        None => (String::new(), String::new(), Duration::ZERO, Duration::ZERO),
    };
    let cookie = |name, value, path, ttl| {
        Cookie::build((name, value))
            .http_only(true)
            .secure(cfg.secure_cookies)
            .same_site(SameSite::Lax)
            .path(path)
            .max_age(ttl)
            .build()
    };
    CookieJar::new()
        .add(cookie("access_token", access, "/", access_ttl))
        .add(cookie(
            "refresh_token",
            refresh,
            "/api/v1/auth/refresh",
            refresh_ttl,
        ))
}

fn signed_in(cfg: &HttpConfig, tokens: AuthResult, status: StatusCode) -> LoginResponse {
    let identity = tokens.identity;
    (status, cookies(cfg, Some(tokens)), Json(identity))
}
