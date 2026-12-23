use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::{create_user, initialize_admin, user_data},
    responses::{created_user_response, email_already_exists, username_already_exists},
};
use sea_orm::{ConnectionTrait, DatabaseConnection};
use serde_json::json;

const PATH: &str = "/api/v1/admins/initialize";

pub fn tests(suite: &mut Suite) {
    suite.test("creates_admin_without_session", |client| async move {
        let response = client.post(PATH).json(user_data()).await;

        assert_response(&response, 201, created_user_response());
        assert!(response.cookies.is_empty());
    });

    suite.test("rejects_weak_password", |client| async move {
        let mut data = user_data();
        data.password = "я".repeat(9);

        let response = client.post(PATH).json(data).await;

        assert_error_response(&response, 422, ErrorCode::WeakPassword);
    });

    suite.test("requires_first_name", |client| async move {
        let mut data = json!(user_data());
        data.as_object_mut().unwrap().remove("first_name");

        let response = client.post(PATH).json(data).await;

        assert_error_response(&response, 422, ErrorCode::InvalidBody);
    });

    suite.test("rejects_second_admin", |client| async move {
        initialize_admin(&client).await;

        let response = client.post(PATH).json(user_data()).await;

        assert_error_response(&response, 409, ErrorCode::AdminAlreadyInitialized);
    });

    suite.test(
        "checks_existing_admin_before_password",
        |client| async move {
            initialize_admin(&client).await;
            let mut data = user_data();
            data.password = "short".into();

            let response = client.post(PATH).json(data).await;

            assert_error_response(&response, 409, ErrorCode::AdminAlreadyInitialized);
        },
    );

    suite.test(
        "only_one_concurrent_request_succeeds",
        |client| async move {
            let (a, b) = tokio::join!(
                client.post(PATH).json(user_data()),
                client.post(PATH).json(user_data()),
            );

            let (created, conflict) = if a.status == 201 { (a, b) } else { (b, a) };
            assert_response(&created, 201, created_user_response());
            assert_error_response(&conflict, 409, ErrorCode::AdminAlreadyInitialized);
        },
    );

    suite.test("rejects_taken_username", |client| async move {
        let user = create_user(&client).await;
        let mut data = user_data();
        data.username = user.data.username;

        let response = client.post(PATH).json(&data).await;

        assert_response(&response, 409, username_already_exists(&data.username));
    });

    suite.test(
        "email_conflict_does_not_promote_user",
        |client| async move {
            let user = create_user(&client).await;
            let mut data = user_data();
            data.email = user.data.email.to_ascii_lowercase();

            let response = client.post(PATH).json(&data).await;

            assert_response(&response, 409, email_already_exists(&data.email));
            let admins = client
                .get("/api/v1/admins")
                .cookie(&user.access)
                .send()
                .await;
            assert_error_response(&admins, 403, ErrorCode::Forbidden);
            let state = client.get("/api/v1/admins/initialized").send().await;
            assert_response(&state, 200, json!({"initialized": false}));
            initialize_admin(&client).await;
        },
    );

    suite.container_test(
        "rolls_back_user_when_admin_insert_fails",
        |app| async move {
            let db = app.get::<DatabaseConnection>().await.unwrap();
            let client = Client::new(app);
            let data = user_data();
            db.execute_unprepared("ALTER TABLE admins ADD CONSTRAINT reject_admin CHECK (false)")
                .await
                .unwrap();

            let response = client.post(PATH).json(&data).await;

            assert_error_response(&response, 500, ErrorCode::InternalError);
            db.execute_unprepared("ALTER TABLE admins DROP CONSTRAINT reject_admin")
                .await
                .unwrap();
            let retry = client.post(PATH).json(data).await;
            assert_response(&retry, 201, created_user_response());
        },
    );
}
