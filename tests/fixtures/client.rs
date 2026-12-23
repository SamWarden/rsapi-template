use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, header},
};
use axum_extra::extract::cookie::Cookie;
use froodi::async_impl::Container;
use sea_orm::DatabaseConnection;
use serde::Serialize;
use serde_json::Value;
use tower::ServiceExt;
use user_service::presentation::api;

pub struct Client {
    router: Router,
}

pub struct TestRequest {
    router: Router,
    request: axum::http::request::Builder,
}

pub struct Response {
    pub status: u16,
    pub body: Value,
    pub cookies: Vec<Cookie<'static>>,
}

impl Client {
    pub fn new(container: Container) -> Self {
        Self {
            router: api::router(container),
        }
    }

    pub async fn with_closed_pool(container: Container) -> Self {
        let pool = container.get::<DatabaseConnection>().await.unwrap();
        pool.close_by_ref().await.unwrap();
        Self::new(container)
    }

    pub fn get(&self, path: impl AsRef<str>) -> TestRequest {
        self.request(Method::GET, path.as_ref())
    }

    pub fn post(&self, path: impl AsRef<str>) -> TestRequest {
        self.request(Method::POST, path.as_ref())
    }

    pub fn put(&self, path: impl AsRef<str>) -> TestRequest {
        self.request(Method::PUT, path.as_ref())
    }

    fn request(&self, method: Method, path: &str) -> TestRequest {
        TestRequest {
            router: self.router.clone(),
            request: Request::builder().method(method).uri(path),
        }
    }
}

impl TestRequest {
    pub fn cookie(mut self, cookie: &str) -> Self {
        self.request = self.request.header(header::COOKIE, cookie);
        self
    }

    pub async fn send(self) -> Response {
        self.execute(Body::empty()).await
    }

    pub async fn json(mut self, data: impl Serialize) -> Response {
        self.request = self
            .request
            .header(header::CONTENT_TYPE, "application/json");
        self.execute(Body::from(serde_json::to_vec(&data).unwrap()))
            .await
    }

    async fn execute(self, body: Body) -> Response {
        let request = self.request.body(body).unwrap();
        let response = self.router.oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let cookies = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|value| Cookie::parse(value.to_str().unwrap().to_owned()).unwrap())
            .collect();
        let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        Response {
            status,
            body,
            cookies,
        }
    }
}

impl Response {
    #[track_caller]
    pub fn cookie(&self, name: &str) -> &Cookie<'static> {
        self.cookies
            .iter()
            .find(|cookie| cookie.name() == name)
            .unwrap_or_else(|| panic!("Missing cookie {name}"))
    }

    pub fn access(&self) -> String {
        format!("access_token={}", self.cookie("access_token").value())
    }

    pub fn refresh(&self) -> String {
        format!("refresh_token={}", self.cookie("refresh_token").value())
    }
}
