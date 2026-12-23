use axum::{
    extract::{
        FromRequest, FromRequestParts,
        rejection::{JsonRejection, PathRejection},
    },
    http::request::Parts,
    response::Response,
};
use axum_extra::extract::QueryRejection;

use super::errors::reject;

pub struct Json<T> {
    pub value: T,
}

pub struct Path<T> {
    pub value: T,
}

pub struct Query<T> {
    pub value: T,
}

impl<S, T> FromRequest<S> for Json<T>
where
    axum::Json<T>: FromRequest<S, Rejection = JsonRejection>,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: axum::extract::Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(value)) => Ok(Self { value }),
            Err(err) => Err(reject(err.status(), "INVALID_BODY", "Invalid request body")),
        }
    }
}

impl<S, T> FromRequestParts<S> for Path<T>
where
    axum::extract::Path<T>: FromRequestParts<S, Rejection = PathRejection>,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match axum::extract::Path::<T>::from_request_parts(parts, state).await {
            Ok(axum::extract::Path(value)) => Ok(Self { value }),
            Err(err) => Err(reject(
                err.status(),
                "INVALID_PATH",
                "Invalid path parameter",
            )),
        }
    }
}

impl<S, T> FromRequestParts<S> for Query<T>
where
    axum_extra::extract::Query<T>: FromRequestParts<S, Rejection = QueryRejection>,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match axum_extra::extract::Query::<T>::from_request_parts(parts, state).await {
            Ok(axum_extra::extract::Query(value)) => Ok(Self { value }),
            Err(err) => Err(reject(
                err.status(),
                "INVALID_QUERY",
                "Invalid query parameter",
            )),
        }
    }
}
