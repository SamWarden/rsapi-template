use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::Suite,
    generators::{create_user, initialize_admin},
    responses::user_response,
};
use uuid::Uuid;

pub fn tests(suite: &mut Suite) {
    suite.test("requires_authentication", |client| async move {
        let response = client
            .get(format!("/api/v1/users/{}", Uuid::new_v4()))
            .send()
            .await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("requires_admin_even_for_own_id", |client| async move {
        let user = create_user(&client).await;

        let response = client.get(user.path()).cookie(&user.access).send().await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });

    suite.test("returns_requested_profile", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;

        let response = client.get(user.path()).cookie(&admin.access).send().await;

        assert_response(&response, 200, user_response(&user));
    });

    suite.test("rejects_invalid_id", |client| async move {
        let admin = initialize_admin(&client).await;

        let response = client
            .get("/api/v1/users/bad-id")
            .cookie(&admin.access)
            .send()
            .await;

        assert_error_response(&response, 400, ErrorCode::InvalidPath);
    });

    suite.test("unknown_user", |client| async move {
        let admin = initialize_admin(&client).await;
        let path = format!("/api/v1/users/{}", Uuid::new_v4());

        let response = client.get(path).cookie(&admin.access).send().await;

        assert_error_response(&response, 404, ErrorCode::UserNotFound);
    });
}
