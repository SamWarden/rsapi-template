use crate::{
    checkers::{assert_response, assert_session_cookies},
    dto::{Auth, UserData},
    fixtures::{Client, Response},
    responses::session_response,
};
use serde_json::Value;
use uuid::Uuid;

impl Auth {
    pub fn from_response(data: UserData, response: &Response) -> Self {
        assert_session_cookies(response);
        Self {
            id: serde_json::from_value(response.body["user_id"].clone()).unwrap(),
            session_id: serde_json::from_value(response.body["session_id"].clone()).unwrap(),
            access: response.access(),
            refresh: response.refresh(),
            data,
        }
    }
}

pub fn user_data() -> UserData {
    let username = format!("User_{}", Uuid::new_v4().simple());
    UserData {
        email: format!("{username}@example.org"),
        password: Uuid::new_v4().to_string(),
        username,
        first_name: "Ada".into(),
        last_name: Some("Lovelace".into()),
    }
}

pub async fn create_user(client: &Client) -> Auth {
    create_user_with(client, user_data()).await
}

pub async fn create_user_with(client: &Client, data: UserData) -> Auth {
    let response = client.post("/api/v1/auth/email/signup").json(&data).await;
    assert_response(&response, 201, session_response());
    Auth::from_response(data, &response)
}

pub async fn deactivate(client: &Client, admin: &Auth, user: &Auth) {
    let response = client
        .post(format!("{}/deactivate", user.path()))
        .cookie(&admin.access)
        .send()
        .await;
    assert_response(&response, 204, Value::Null);
}
