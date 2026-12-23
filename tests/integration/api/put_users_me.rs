use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::create_user,
    responses::{user_response, username_already_exists},
};
use serde_json::json;
use time::{Duration, OffsetDateTime};
use user_service::infra::clock::UtcClock;

const PATH: &str = "/api/v1/users/me";

pub fn tests(suite: &mut Suite) {
    suite.container_test("rejects_missing_token_before_db", |app| async move {
        let client = Client::with_closed_pool(app).await;

        let response = client.put(PATH).json(json!({"first_name":"Ann"})).await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.container_test("preserves_creation_time_on_update", |app| async move {
        let clock = app.get::<UtcClock>().await.unwrap();
        let client = Client::new(app);
        let start = OffsetDateTime::UNIX_EPOCH + Duration::DAY;
        clock.set_time(start);
        let user = create_user(&client).await;
        clock.set_time(start + Duration::MINUTE);

        let response = client
            .put(PATH)
            .cookie(&user.access)
            .json(json!({"last_name":"Byron"}))
            .await;

        let mut expected = user_response(&user);
        expected["last_name"] = json!("Byron");
        expected["created_at"] = json!("1970-01-02T00:00:00Z");
        expected["updated_at"] = json!("1970-01-02T00:01:00Z");
        assert_response(&response, 200, expected);
    });

    suite.test(
        "trims_name_and_clears_omitted_surname",
        |client| async move {
            let user = create_user(&client).await;
            let update = json!({"username":user.data.username, "first_name":" Ann "});

            let response = client.put(PATH).cookie(&user.access).json(update).await;

            let mut expected = user_response(&user);
            expected["first_name"] = json!("Ann");
            expected["last_name"] = json!(null);
            assert_response(&response, 200, expected);
        },
    );

    for (name, surname) in [
        ("sets_surname", json!("Byron")),
        ("clears_surname", json!(null)),
    ] {
        suite.test(name, move |client| async move {
            let user = create_user(&client).await;

            let response = client
                .put(PATH)
                .cookie(&user.access)
                .json(json!({"last_name":surname}))
                .await;

            let mut expected = user_response(&user);
            expected["last_name"] = surname;
            assert_response(&response, 200, expected.clone());
            let saved = client.get(PATH).cookie(&user.access).send().await;
            assert_response(&saved, 200, expected);
        });
    }

    for (name, body, code) in [
        (
            "short_username",
            json!({"username":"no"}),
            ErrorCode::InvalidUsername,
        ),
        (
            "null_username",
            json!({"username":null,"first_name":"Ada"}),
            ErrorCode::InvalidBody,
        ),
        (
            "null_first_name",
            json!({"first_name":null,"username":"other"}),
            ErrorCode::InvalidBody,
        ),
        (
            "status_change",
            json!({"status":"inactive"}),
            ErrorCode::InvalidBody,
        ),
        (
            "email_change",
            json!({"email":"other@example.org"}),
            ErrorCode::InvalidBody,
        ),
        (
            "blank_surname",
            json!({"last_name":"  "}),
            ErrorCode::InvalidProfile,
        ),
    ] {
        suite.test(&format!("rejects_{name}"), move |client| async move {
            let user = create_user(&client).await;

            let response = client.put(PATH).cookie(&user.access).json(body).await;

            assert_error_response(&response, 422, code);
        });
    }

    suite.test("rejects_taken_username", |client| async move {
        let alice = create_user(&client).await;
        let bob = create_user(&client).await;
        let update = json!({"username": alice.data.username});

        let response = client.put(PATH).cookie(&bob.access).json(update).await;

        assert_response(
            &response,
            409,
            username_already_exists(&alice.data.username),
        );
    });

    suite.test("only_one_user_can_claim_a_username", |client| async move {
        let alice = create_user(&client).await;
        let bob = create_user(&client).await;
        let update = json!({"username":"carol"});

        let (a, b) = tokio::join!(
            client.put(PATH).cookie(&alice.access).json(&update),
            client.put(PATH).cookie(&bob.access).json(&update),
        );

        let (winner, success, conflict) = if a.status == 200 {
            (&alice, a, b)
        } else {
            (&bob, b, a)
        };
        let mut expected = user_response(winner);
        expected["username"] = json!("carol");
        expected["last_name"] = json!(null);
        assert_response(&success, 200, expected);
        assert_response(&conflict, 409, username_already_exists("carol"));
    });
}
