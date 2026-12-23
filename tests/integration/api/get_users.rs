use crate::{
    checkers::assert_response,
    fixtures::Suite,
    generators::{create_user, create_user_with, deactivate, initialize_admin, user_data},
    responses::{page_response, user_response},
};
use serde_json::json;

const PATH: &str = "/api/v1/users";

pub fn tests(suite: &mut Suite) {
    super::lists::common_cases(suite, PATH);

    suite.test("combines_repeated_ids_and_statuses", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        create_user(&client).await;
        deactivate(&client, &admin, &user).await;
        let path = format!(
            "{PATH}?user_id={}&user_id={}&status=active&status=inactive&sort_by=id&order_by=asc",
            admin.id, user.id
        );

        let response = client.get(path).cookie(&admin.access).send().await;

        let mut inactive = user_response(&user);
        inactive["status"] = json!("inactive");
        let page = page_response(vec![user_response(&admin), inactive], 2, 20, 0);
        assert_response(&response, 200, page);
    });

    suite.test("filters_by_status", |client| async move {
        let admin = initialize_admin(&client).await;
        let user = create_user(&client).await;
        deactivate(&client, &admin, &user).await;

        let response = client
            .get(format!("{PATH}?status=inactive"))
            .cookie(&admin.access)
            .send()
            .await;

        let mut inactive = user_response(&user);
        inactive["status"] = json!("inactive");
        assert_response(&response, 200, page_response(vec![inactive], 1, 20, 0));
    });

    suite.test(
        "sorts_before_paginating_and_counts_all_matches",
        |client| async move {
            let admin = initialize_admin(&client).await;
            let mut data = user_data();
            data.username = "Alpha".into();
            let user = create_user_with(&client, data).await;
            create_user(&client).await;
            let path = format!(
                "{PATH}?user_id={}&user_id={}&sort_by=username&order_by=desc&limit=1&offset=1",
                user.id, admin.id
            );

            let response = client.get(path).cookie(&admin.access).send().await;

            assert_response(
                &response,
                200,
                page_response(vec![user_response(&user)], 2, 1, 1),
            );
        },
    );
}
