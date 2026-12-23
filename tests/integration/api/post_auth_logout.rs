use crate::{
    checkers::{assert_cleared_cookies, assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::{create_user, login},
    responses::{refreshed_session_response, user_response},
};
use serde_json::Value;

const PATH: &str = "/api/v1/auth/logout";

pub fn tests(suite: &mut Suite) {
    suite.test("clears_both_cookies", |client| async move {
        let user = create_user(&client).await;

        let response = client.post(PATH).cookie(&user.access).send().await;

        assert_response(&response, 204, Value::Null);
        assert_cleared_cookies(&response);
    });

    suite.container_test("anonymous_logout_skips_database", |app| async move {
        let client = Client::with_closed_pool(app).await;

        let response = client.post(PATH).send().await;

        assert_response(&response, 204, Value::Null);
        assert_cleared_cookies(&response);
    });

    suite.test("rejects_invalid_token", |client| async move {
        let response = client
            .post(PATH)
            .cookie("access_token=invalid")
            .send()
            .await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("rejects_refresh_as_access", |client| async move {
        let user = create_user(&client).await;
        let cookie = user.refresh.replace("refresh_token=", "access_token=");

        let response = client.post(PATH).cookie(&cookie).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("is_idempotent", |client| async move {
        let user = create_user(&client).await;
        let first = client.post(PATH).cookie(&user.access).send().await;
        assert_response(&first, 204, Value::Null);

        let response = client.post(PATH).cookie(&user.access).send().await;

        assert_response(&response, 204, Value::Null);
    });

    suite.test("revokes_rotated_session", |client| async move {
        let user = create_user(&client).await;
        let rotated = client
            .post("/api/v1/auth/refresh")
            .cookie(&user.refresh)
            .send()
            .await;
        assert_response(&rotated, 200, refreshed_session_response(&user));

        let response = client.post(PATH).cookie(&rotated.access()).send().await;

        assert_response(&response, 204, Value::Null);
        let me = client
            .get("/api/v1/users/me")
            .cookie(&user.access)
            .send()
            .await;
        assert_error_response(&me, 401, ErrorCode::Unauthorized);
        let refresh = client
            .post("/api/v1/auth/refresh")
            .cookie(&rotated.refresh())
            .send()
            .await;
        assert_error_response(&refresh, 401, ErrorCode::Unauthorized);
    });

    suite.test("preserves_other_sessions", |client| async move {
        let user = create_user(&client).await;
        let second = login(&client, &user.data).await;

        let response = client.post(PATH).cookie(&user.access).send().await;

        assert_response(&response, 204, Value::Null);
        let me = client
            .get("/api/v1/users/me")
            .cookie(&second.access)
            .send()
            .await;
        assert_response(&me, 200, user_response(&user));
    });
}
