use crate::{
    checkers::{assert_error_response, assert_response, assert_session_cookies},
    dto::ErrorCode,
    fixtures::{Client, Suite},
    generators::{create_user, expire_session},
    responses::{refreshed_session_response, user_response},
};
use time::{Duration, OffsetDateTime};
use user_service::infra::clock::UtcClock;

const PATH: &str = "/api/v1/auth/refresh";

pub fn tests(suite: &mut Suite) {
    suite.test("requires_refresh_cookie", |client| async move {
        let response = client.post(PATH).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("rejects_access_token", |client| async move {
        let user = create_user(&client).await;
        let cookie = user.access.replace("access_token=", "refresh_token=");

        let response = client.post(PATH).cookie(&cookie).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test(
        "rotates_both_cookies_for_same_session",
        |client| async move {
            let user = create_user(&client).await;

            let response = client.post(PATH).cookie(&user.refresh).send().await;

            assert_response(&response, 200, refreshed_session_response(&user));
            assert_session_cookies(&response);
            assert_ne!(response.refresh(), user.refresh);
            assert_ne!(response.access(), user.access);
            let me = client
                .get("/api/v1/users/me")
                .cookie(&response.access())
                .send()
                .await;
            assert_response(&me, 200, user_response(&user));
        },
    );

    suite.container_test("refreshes_after_access_expires", |app| async move {
        let clock = app.get::<UtcClock>().await.unwrap();
        let client = Client::new(app);
        let start = OffsetDateTime::UNIX_EPOCH + Duration::DAY;
        clock.set_time(start);
        let user = create_user(&client).await;
        clock.set_time(start + Duration::minutes(90));
        let me = client
            .get("/api/v1/users/me")
            .cookie(&user.access)
            .send()
            .await;
        assert_error_response(&me, 401, ErrorCode::Unauthorized);

        let response = client.post(PATH).cookie(&user.refresh).send().await;

        assert_response(&response, 200, refreshed_session_response(&user));
        let me = client
            .get("/api/v1/users/me")
            .cookie(&response.access())
            .send()
            .await;
        assert_response(&me, 200, user_response(&user));
    });

    suite.test("rejects_previous_token_immediately", |client| async move {
        let user = create_user(&client).await;
        let first = client.post(PATH).cookie(&user.refresh).send().await;
        assert_response(&first, 200, refreshed_session_response(&user));

        let response = client.post(PATH).cookie(&user.refresh).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });

    suite.test("allows_only_one_concurrent_rotation", |client| async move {
        let user = create_user(&client).await;

        let (a, b) = tokio::join!(
            client.post(PATH).cookie(&user.refresh).send(),
            client.post(PATH).cookie(&user.refresh).send()
        );

        let (rotated, rejected) = if a.status == 200 { (a, b) } else { (b, a) };
        assert_response(&rotated, 200, refreshed_session_response(&user));
        assert_error_response(&rejected, 401, ErrorCode::Unauthorized);
    });

    suite.container_test("rejects_expired_session", |app| async move {
        let client = Client::new(app.clone());
        let user = create_user(&client).await;
        expire_session(&app, user.session_id).await;

        let response = client.post(PATH).cookie(&user.refresh).send().await;

        assert_error_response(&response, 401, ErrorCode::Unauthorized);
    });
}
