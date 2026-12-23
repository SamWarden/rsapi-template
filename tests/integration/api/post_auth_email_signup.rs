use crate::{
    checkers::{assert_error_response, assert_response, assert_session_cookies},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::{create_user, create_user_with, user_data},
    responses::{email_already_exists, session_response, username_already_exists},
};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use sea_orm::{ConnectionTrait, DatabaseConnection, raw_sql};
use serde_json::json;
use time::{Duration, OffsetDateTime};
use user_service::infra::clock::UtcClock;

const PATH: &str = "/api/v1/auth/email/signup";

pub fn tests(suite: &mut Suite) {
    suite.test("opens_session", |client| async move {
        let response = client.post(PATH).json(user_data()).await;

        assert_response(&response, 201, session_response());
        assert_session_cookies(&response);
    });

    suite.container_test(
        "stores_a_fresh_salt_in_each_password_hash",
        |app| async move {
            let db = app.get::<DatabaseConnection>().await.unwrap();
            let client = Client::new(app);
            let first = create_user(&client).await;
            let mut second = user_data();
            second.password.clone_from(&first.data.password);
            create_user_with(&client, second).await;

            let rows = db
                .query_all_raw(raw_sql!(Postgres, "SELECT password_hash FROM users"))
                .await
                .unwrap();
            assert_eq!(rows.len(), 2);
            let mut salts = Vec::new();
            for row in rows {
                let stored: String = row.try_get_by_index(0).unwrap();
                let hash = PasswordHash::new(&stored).unwrap();
                assert_eq!(hash.algorithm.as_str(), "argon2id");
                Argon2::default()
                    .verify_password(first.data.password.as_bytes(), &hash)
                    .unwrap();
                salts.push(hash.salt.expect("missing salt in password_hash"));
            }
            assert_ne!(salts[0], salts[1]);
        },
    );

    suite.container_test(
        "rolls_back_user_when_session_insert_fails",
        |app| async move {
            let db = app.get::<DatabaseConnection>().await.unwrap();
            let client = Client::new(app);
            let data = user_data();
            db.execute_unprepared(
                "ALTER TABLE sessions ADD CONSTRAINT reject_session CHECK (false)",
            )
            .await
            .unwrap();

            let response = client.post(PATH).json(&data).await;

            assert_error_response(&response, 500, ErrorCode::InternalError);
            assert!(response.cookies.is_empty());
            db.execute_unprepared("ALTER TABLE sessions DROP CONSTRAINT reject_session")
                .await
                .unwrap();
            let retry = client.post(PATH).json(data).await;
            assert_response(&retry, 201, session_response());
        },
    );

    suite.container_test(
        "generates_uuid_v7_ids_independently_of_the_application_clock",
        |app| async move {
            let clock = app.get::<UtcClock>().await.unwrap();
            let client = Client::new(app);
            clock.set_time(OffsetDateTime::UNIX_EPOCH + Duration::DAY);

            let user = create_user(&client).await;

            for id in [user.id, user.session_id] {
                assert_eq!(id.get_version_num(), 7);
                assert_ne!(id.get_timestamp().unwrap().to_unix(), (86_400, 0));
            }
            assert!(user.id < user.session_id);
        },
    );

    suite.test("requires_first_name", |client| async move {
        let mut data = json!(user_data());
        data.as_object_mut().unwrap().remove("first_name");

        let response = client.post(PATH).json(data).await;

        assert_error_response(&response, 422, ErrorCode::InvalidBody);
    });

    suite.test("accepts_null_surname", |client| async move {
        let mut data = user_data();
        data.last_name = None;

        let response = client.post(PATH).json(data).await;

        assert_response(&response, 201, session_response());
    });

    for (name, field, value, code) in [
        ("invalid_email", "email", "invalid", ErrorCode::InvalidEmail),
        (
            "username_special_character",
            "username",
            "abc!d",
            ErrorCode::InvalidUsername,
        ),
        (
            "username_too_short",
            "username",
            "abcd",
            ErrorCode::InvalidUsername,
        ),
        (
            "blank_first_name",
            "first_name",
            " ",
            ErrorCode::InvalidProfile,
        ),
        (
            "short_password",
            "password",
            "short",
            ErrorCode::WeakPassword,
        ),
    ] {
        suite.test(name, move |client| async move {
            let mut data = json!(user_data());
            data[field] = json!(value);

            let response = client.post(PATH).json(data).await;

            assert_error_response(&response, 422, code);
        });
    }

    suite.test("rejects_duplicate_username", |client| async move {
        let user = create_user(&client).await;
        let mut data = user_data();
        data.username = user.data.username;

        let response = client.post(PATH).json(&data).await;

        assert_response(&response, 409, username_already_exists(&data.username));
    });

    suite.test("email_uniqueness_ignores_case", |client| async move {
        let user = create_user(&client).await;
        let mut data = user_data();
        data.email = user.data.email.to_ascii_uppercase();

        let response = client.post(PATH).json(&data).await;

        assert_response(&response, 409, email_already_exists(&data.email));
    });
}
