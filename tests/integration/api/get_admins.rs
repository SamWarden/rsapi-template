use crate::{
    checkers::assert_response,
    fixtures::{Client, Suite},
    generators::{create_user, grant_admin, initialize_admin},
    responses::{page_response, user_response},
};

const PATH: &str = "/api/v1/admins";

pub fn tests(suite: &mut Suite) {
    super::lists::common_cases(suite, PATH);

    suite.test(
        "excludes_non_admins_from_filtered_page",
        |client| async move {
            let admin = initialize_admin(&client).await;
            let user = create_user(&client).await;
            let path = format!(
                "{PATH}?user_id={}&user_id={}&status=active&status=inactive&limit=1",
                admin.id, user.id
            );

            let response = client.get(path).cookie(&admin.access).send().await;

            assert_response(
                &response,
                200,
                page_response(vec![user_response(&admin)], 1, 1, 0),
            );
        },
    );

    suite.test(
        "returns_empty_page_for_unmatched_status",
        |client| async move {
            let admin = initialize_admin(&client).await;

            let response = client
                .get(format!("{PATH}?status=inactive"))
                .cookie(&admin.access)
                .send()
                .await;

            assert_response(&response, 200, page_response(vec![], 0, 20, 0));
        },
    );

    suite.container_test("filters_by_admin_id", |app| async move {
        let client = Client::new(app.clone());
        let admin = initialize_admin(&client).await;
        let other = create_user(&client).await;
        grant_admin(&app, other.id).await;
        let path = format!("{PATH}?user_id={}", other.id);

        let response = client.get(path).cookie(&admin.access).send().await;

        let page = page_response(vec![user_response(&other)], 1, 20, 0);
        assert_response(&response, 200, page);
    });

    suite.container_test("paginates_admins", |app| async move {
        let client = Client::new(app.clone());
        let admin = initialize_admin(&client).await;
        let other = create_user(&client).await;
        grant_admin(&app, other.id).await;
        let path = format!("{PATH}?sort_by=id&order_by=asc&limit=1&offset=1");

        let response = client.get(path).cookie(&admin.access).send().await;

        assert_response(
            &response,
            200,
            page_response(vec![user_response(&other)], 2, 1, 1),
        );
    });
}
