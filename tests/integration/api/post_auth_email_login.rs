use crate::{
    checkers::{assert_error_response, assert_response, assert_session_cookies, types::UUID},
    dto::ErrorCode,
    fixtures::Suite,
    generators::{create_user, deactivate, initialize_admin, user_data},
};
use serde_json::json;

const PATH: &str = "/api/v1/auth/email/login";

pub fn tests(suite: &mut Suite) {
    suite.test(
        "opens_new_session_ignoring_email_case",
        |client| async move {
            let user = create_user(&client).await;
            let mut credentials = user.data.credentials();
            credentials["email"] = json!(user.data.email.to_ascii_lowercase());

            let response = client.post(PATH).json(credentials).await;

            assert_response(
                &response,
                200,
                json!({"user_id":user.id, "session_id":UUID}),
            );
            assert_ne!(response.body["session_id"], user.session_id.to_string());
            assert_session_cookies(&response);
        },
    );

    suite.test("rejects_invalid_email", |client| async move {
        let mut credentials = user_data().credentials();
        credentials["email"] = json!("invalid");

        let response = client.post(PATH).json(credentials).await;

        assert_error_response(&response, 422, ErrorCode::InvalidEmail);
    });

    suite.test("rejects_wrong_password", |client| async move {
        let user = create_user(&client).await;
        let mut credentials = user.data.credentials();
        credentials["password"] = json!("wrong");

        let response = client.post(PATH).json(credentials).await;

        assert_error_response(&response, 401, ErrorCode::InvalidCredentials);
    });

    suite.test("rejects_unknown_email", |client| async move {
        let response = client.post(PATH).json(user_data().credentials()).await;

        assert_error_response(&response, 401, ErrorCode::InvalidCredentials);
    });

    suite.test("rejects_inactive_user", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        deactivate(&client, &admin, &user).await;

        let response = client.post(PATH).json(user.data.credentials()).await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });
}
