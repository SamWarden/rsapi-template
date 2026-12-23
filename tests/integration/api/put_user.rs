use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::Suite,
    generators::{create_user, initialize_admin},
    responses::{user_response, username_already_exists},
};
use serde_json::{Value, json};
use uuid::Uuid;

pub fn tests(suite: &mut Suite) {
    suite.test("requires_authentication", |client| async move {
        let path = format!("/api/v1/users/{}", Uuid::new_v4());

        let response = client.put(path).json(json!({"first_name":"Ann"})).await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("owner_can_update_by_id", |client| async move {
        let user = create_user(&client).await;
        let update = json!({"first_name":"Alice"});

        let response = client
            .put(user.path())
            .cookie(&user.access)
            .json(update)
            .await;

        let mut expected = user_response(&user);
        expected["first_name"] = json!("Alice");
        expected["last_name"] = Value::Null;
        assert_response(&response, 200, expected.clone());
        let me = client
            .get("/api/v1/users/me")
            .cookie(&user.access)
            .send()
            .await;
        assert_response(&me, 200, expected);
    });

    suite.test("rejects_other_user", |client| async move {
        let user = create_user(&client).await;
        let other = create_user(&client).await;
        let update = json!({"first_name":"Bob"});

        let response = client
            .put(user.path())
            .cookie(&other.access)
            .json(update)
            .await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });

    suite.test("rejects_revoked_owner_session", |client| async move {
        let user = create_user(&client).await;
        let logout = client
            .post("/api/v1/auth/logout")
            .cookie(&user.access)
            .send()
            .await;
        assert_response(&logout, 204, Value::Null);

        let response = client
            .put(user.path())
            .cookie(&user.access)
            .json(json!({"first_name":"Bob"}))
            .await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("admin_cannot_assign_taken_username", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        let update = json!({"username":admin.data.username});

        let response = client
            .put(user.path())
            .cookie(&admin.access)
            .json(update)
            .await;

        assert_response(
            &response,
            409,
            username_already_exists(&admin.data.username),
        );
    });

    suite.test("admin_cannot_update_email", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        let update = json!({"email":"other@example.org"});

        let response = client
            .put(user.path())
            .cookie(&admin.access)
            .json(update)
            .await;

        assert_error_response(&response, 422, ErrorCode::InvalidBody);
    });

    for (name, update) in [
        (
            "admin_updates_profile",
            json!({"username":"user_2","last_name":"Lee"}),
        ),
        ("admin_clears_surname", json!({"last_name":null})),
    ] {
        suite.test(name, move |client| async move {
            let admin = initialize_admin(&client).await;
            let user = create_user(&client).await;

            let response = client
                .put(user.path())
                .cookie(&admin.access)
                .json(&update)
                .await;

            let mut expected = user_response(&user);
            for (key, value) in update.as_object().unwrap() {
                expected[key] = value.clone();
            }
            assert_response(&response, 200, expected.clone());
            let saved = client.get(user.path()).cookie(&admin.access).send().await;
            assert_response(&saved, 200, expected);
        });
    }
}
