use crate::{
    checkers::{assert_error_response, assert_response},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::{create_user, initialize_admin, login, revoke_admin, user_data},
    responses::{
        created_user_response, email_already_exists, user_response, username_already_exists,
    },
};
use sea_orm::{
    ConnectionTrait, DatabaseConnection,
    sea_query::{Expr, ExprTrait, Query},
};
use uuid::Uuid;

const PATH: &str = "/api/v1/users";

pub fn tests(suite: &mut Suite) {
    suite.container_test("requires_authentication", |app| async move {
        let client = Client::with_closed_pool(app).await;

        let response = client.post(PATH).json(user_data()).await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("requires_admin", |client| async move {
        let user = create_user(&client).await;
        let data = user_data();

        let response = client.post(PATH).cookie(&user.access).json(&data).await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
        let signup = client.post("/api/v1/auth/email/signup").json(&data).await;
        assert_response(&signup, 201, crate::responses::session_response());
    });

    suite.container_test("checks_current_admin_membership", |app| async move {
        let client = Client::new(app.clone());
        let admin = initialize_admin(&client).await;
        revoke_admin(&app, admin.id).await;

        let response = client
            .post(PATH)
            .cookie(&admin.access)
            .json(user_data())
            .await;

        assert_error_response(&response, 403, ErrorCode::Forbidden);
    });

    suite.container_test("creates_user_without_session", |app| async move {
        let client = Client::new(app.clone());
        let admin = initialize_admin(&client).await;

        let response = client
            .post(PATH)
            .cookie(&admin.access)
            .json(user_data())
            .await;

        assert_response(&response, 201, created_user_response());
        assert!(response.cookies.is_empty());
        let user_id: Uuid = serde_json::from_value(response.body["user_id"].clone()).unwrap();
        let db = app.get::<DatabaseConnection>().await.unwrap();
        let sessions = Query::select()
            .column("id")
            .from("sessions")
            .and_where(Expr::col("user_id").eq(user_id))
            .to_owned();
        assert!(db.query_one(&sessions).await.unwrap().is_none());
        let me = client
            .get("/api/v1/users/me")
            .cookie(&admin.access)
            .send()
            .await;
        assert_response(&me, 200, user_response(&admin));
    });

    suite.test(
        "created_user_can_sign_in_as_regular_user",
        |client| async move {
            let admin = initialize_admin(&client).await;
            let mut data = user_data();
            data.last_name = None;

            let response = client.post(PATH).cookie(&admin.access).json(&data).await;

            assert_response(&response, 201, created_user_response());
            let user = login(&client, &data).await;
            assert_eq!(response.body["user_id"], user.id.to_string());
            let me = client
                .get("/api/v1/users/me")
                .cookie(&user.access)
                .send()
                .await;
            assert_response(&me, 200, user_response(&user));
            let users = client.get(PATH).cookie(&user.access).send().await;
            assert_error_response(&users, 403, ErrorCode::Forbidden);
        },
    );

    suite.test("rejects_weak_password", |client| async move {
        let admin = initialize_admin(&client).await;
        let mut data = user_data();
        data.password = "short".into();

        let response = client.post(PATH).cookie(&admin.access).json(data).await;

        assert_error_response(&response, 422, ErrorCode::WeakPassword);
    });

    suite.test("rejects_taken_username", |client| async move {
        let admin = initialize_admin(&client).await;
        let mut data = user_data();
        data.username = admin.data.username;

        let response = client.post(PATH).cookie(&admin.access).json(&data).await;

        assert_response(&response, 409, username_already_exists(&data.username));
    });

    suite.test("rejects_taken_email", |client| async move {
        let admin = initialize_admin(&client).await;
        let mut data = user_data();
        data.email = admin.data.email.to_ascii_uppercase();

        let response = client.post(PATH).cookie(&admin.access).json(&data).await;

        assert_response(&response, 409, email_already_exists(&data.email));
    });
}
