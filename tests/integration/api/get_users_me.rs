use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::{create_user, create_user_with, expire_session, initialize_admin, user_data},
    responses::user_response,
};

const PATH: &str = "/api/v1/users/me";

pub fn tests(suite: &mut Suite) {
    suite.test("preserves_email_and_username_case", |client| async move {
        let mut data = user_data();
        data.username = "Ali_5".into();
        let user = create_user_with(&client, data).await;

        let response = client.get(PATH).cookie(&user.access).send().await;

        assert_response(&response, 200, user_response(&user));
    });

    suite.test("returns_admin_own_profile", |client| async move {
        let admin = initialize_admin(&client).await;

        let response = client.get(PATH).cookie(&admin.access).send().await;

        assert_response(&response, 200, user_response(&admin));
    });

    suite.test("requires_access_cookie", |client| async move {
        let response = client.get(PATH).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.container_test("rejects_invalid_token_before_db", |app| async move {
        let client = Client::with_closed_pool(app).await;

        let response = client.get(PATH).cookie("access_token=invalid").send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("rejects_refresh_as_access", |client| async move {
        let user = create_user(&client).await;
        let cookie = user.refresh.replace("refresh_token=", "access_token=");

        let response = client.get(PATH).cookie(&cookie).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.container_test("rejects_expired_session", |app| async move {
        let client = Client::new(app.clone());
        let user = create_user(&client).await;
        expire_session(&app, user.session_id).await;

        let response = client.get(PATH).cookie(&user.access).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test(
        "isolates_concurrent_request_identities",
        |client| async move {
            let alice = create_user(&client).await;
            let bob = create_user(&client).await;
            let cookies = format!("theme=dark; {}; {}", alice.access, bob.refresh);

            let (a, b, anonymous) = tokio::join!(
                client.get(PATH).cookie(&cookies).send(),
                client.get(PATH).cookie(&bob.access).send(),
                client.get(PATH).cookie(&alice.refresh).send(),
            );

            assert_response(&a, 200, user_response(&alice));
            assert_response(&b, 200, user_response(&bob));
            assert_error_response(&anonymous, 401, ErrorCode::Unauthorized);
        },
    );
}
