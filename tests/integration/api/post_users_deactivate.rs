use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::Suite,
    generators::{create_user, initialize_admin, login},
};
use serde_json::Value;
use uuid::Uuid;

pub fn tests(suite: &mut Suite) {
    suite.test("requires_authentication", |client| async move {
        let path = format!("/api/v1/users/{}/deactivate", Uuid::new_v4());

        let response = client.post(path).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("requires_admin", |client| async move {
        let user = create_user(&client).await;
        let path = format!("{}/deactivate", user.path());

        let response = client.post(path).cookie(&user.access).send().await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });

    suite.test("admin_cannot_deactivate_self", |client| async move {
        let admin = initialize_admin(&client).await;
        let path = format!("{}/deactivate", admin.path());

        let response = client.post(path).cookie(&admin.access).send().await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });

    suite.test("revokes_all_sessions", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        let second = login(&client, &user.data).await;
        let path = format!("{}/deactivate", user.path());

        let response = client.post(path).cookie(&admin.access).send().await;

        assert_response(&response, 204, Value::Null);
        for session in [user, second] {
            let me = client
                .get("/api/v1/users/me")
                .cookie(&session.access)
                .send()
                .await;
            assert_error_response(&me, 401, ErrorCode::Unauthorized);
        }
    });
}
