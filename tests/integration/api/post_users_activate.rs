use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::Suite,
    generators::{create_user, deactivate, initialize_admin, login},
    responses::user_response,
};
use serde_json::Value;
use uuid::Uuid;

pub fn tests(suite: &mut Suite) {
    suite.test("requires_authentication", |client| async move {
        let path = format!("/api/v1/users/{}/activate", Uuid::new_v4());

        let response = client.post(path).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("requires_admin", |client| async move {
        let user = create_user(&client).await;
        let path = format!("{}/activate", user.path());

        let response = client.post(path).cookie(&user.access).send().await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });

    suite.test("preserves_session_if_already_active", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        let path = format!("{}/activate", user.path());

        let response = client.post(path).cookie(&admin.access).send().await;

        assert_response(&response, 204, Value::Null);
        let me = client
            .get("/api/v1/users/me")
            .cookie(&user.access)
            .send()
            .await;
        assert_response(&me, 200, user_response(&user));
    });

    suite.test("allows_new_login", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        deactivate(&client, &admin, &user).await;
        let path = format!("{}/activate", user.path());

        let response = client.post(path).cookie(&admin.access).send().await;

        assert_response(&response, 204, Value::Null);
        let session = login(&client, &user.data).await;
        assert_eq!(session.id, user.id);
    });

    suite.test("does_not_restore_revoked_sessions", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        let second = login(&client, &user.data).await;
        deactivate(&client, &admin, &user).await;
        let path = format!("{}/activate", user.path());

        let response = client.post(path).cookie(&admin.access).send().await;

        assert_response(&response, 204, Value::Null);
        let refresh = client
            .post("/api/v1/auth/refresh")
            .cookie(&user.refresh)
            .send()
            .await;
        assert_error_response(&refresh, 401, ErrorCode::Unauthorized);
        let me = client
            .get("/api/v1/users/me")
            .cookie(&second.access)
            .send()
            .await;
        assert_error_response(&me, 401, ErrorCode::Unauthorized);
    });
}
