use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::{create_user, grant_admin, initialize_admin, revoke_admin},
    responses::{page_response, user_response},
};

pub(super) fn common_cases(suite: &mut Suite, path: &'static str) {
    suite.test("requires_authentication", move |client| async move {
        let response = client.get(path).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("requires_admin", move |client| async move {
        let user = create_user(&client).await;

        let response = client.get(path).cookie(&user.access).send().await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });

    suite.container_test("honors_grant_with_existing_token", move |app| async move {
        let client = Client::new(app.clone());
        let user = create_user(&client).await;
        grant_admin(&app, user.id).await;

        let response = client.get(path).cookie(&user.access).send().await;

        assert_response(
            &response,
            200,
            page_response(vec![user_response(&user)], 1, 20, 0),
        );
    });

    suite.container_test(
        "honors_revocation_with_existing_token",
        move |app| async move {
            let client = Client::new(app.clone());
            let admin = initialize_admin(&client).await;
            revoke_admin(&app, admin.id).await;

            let response = client.get(path).cookie(&admin.access).send().await;

            assert_error_response(&response, 403, ErrorCode::Forbidden);
            let me = client
                .get("/api/v1/users/me")
                .cookie(&admin.access)
                .send()
                .await;
            assert_response(&me, 200, user_response(&admin));
        },
    );

    for (query, code) in [
        ("limit=0", ErrorCode::InvalidPagination),
        ("limit=101", ErrorCode::InvalidPagination),
        ("order_by=bad", ErrorCode::InvalidQuery),
        ("status=unknown", ErrorCode::InvalidQuery),
        ("user_id=bad", ErrorCode::InvalidQuery),
        ("sort_by=password", ErrorCode::InvalidQuery),
    ] {
        suite.test(&format!("rejects_{query}"), move |client| async move {
            let admin = initialize_admin(&client).await;

            let response = client
                .get(format!("{path}?{query}"))
                .cookie(&admin.access)
                .send()
                .await;

            assert_error_response(&response, 400, code);
        });
    }
}
