use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, header},
};
use froodi::async_impl::Container;
use serde_json::{Value, json};
use tower::ServiceExt;
use user_service::presentation::api;

pub struct Client {
    router: Router,
}

pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub cookies: Vec<String>,
}

impl Reply {
    pub fn expect(self, status: u16) -> Self {
        assert_eq!(self.status, status, "{}", self.body);
        self
    }
    pub fn cookie(&self, name: &str) -> &str {
        self.cookies
            .iter()
            .find(|line| line.starts_with(&format!("{name}=")))
            .unwrap()
            .split(';')
            .next()
            .unwrap()
    }
    pub fn access(&self) -> &str {
        self.cookie("access_token")
    }
    pub fn refresh(&self) -> &str {
        self.cookie("refresh_token")
    }
    pub fn id(&self) -> &str {
        self.body["user_id"].as_str().unwrap()
    }
}

pub fn registration(username: &str) -> Value {
    json!({"email":format!("{username}@example.org"),"password":"secret-pass","username":username,
        "first_name":"Ada","last_name":"Lovelace"})
}

impl Client {
    pub fn new(container: Container) -> Self {
        Self {
            router: api::router(container),
        }
    }

    pub async fn send(&self, method: &str, path: &str, cookie: &str, body: Value) -> Reply {
        let uri = if path.starts_with("/auth")
            || path.starts_with("/users")
            || path.starts_with("/admins")
        {
            format!("/api/v1{path}")
        } else {
            path.to_string()
        };
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .body(if body.is_null() {
                Body::empty()
            } else {
                Body::from(body.to_string())
            })
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let cookies = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|h| h.to_str().unwrap().to_string())
            .collect();
        let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        Reply {
            status,
            body,
            cookies,
        }
    }
    pub async fn get(&self, path: &str, cookie: &str) -> Reply {
        self.send("GET", path, cookie, Value::Null).await
    }
    pub async fn post(&self, path: &str, cookie: &str, body: Value) -> Reply {
        self.send("POST", path, cookie, body).await
    }
    pub async fn signup(&self, user: &str) -> Reply {
        self.post("/auth/email/signup", "", registration(user))
            .await
            .expect(201)
    }
    pub async fn login(&self, user: &str) -> Reply {
        self.post(
            "/auth/email/login",
            "",
            json!({"email":format!("{user}@example.org"),"password":"secret-pass"}),
        )
        .await
    }
    pub async fn admin(&self) -> Reply {
        self.post("/admins/initialize", "", registration("admin"))
            .await
            .expect(201);
        self.login("admin").await.expect(200)
    }
}
