use crate::{checkers::assert_response, fixtures::Suite, generators::initialize_admin};
use serde_json::json;

const PATH: &str = "/api/v1/admins/initialized";

pub fn tests(suite: &mut Suite) {
    suite.test("false_before_setup", |client| async move {
        let response = client.get(PATH).send().await;

        assert_response(&response, 200, json!({"initialized": false}));
    });

    suite.test("true_after_setup", |client| async move {
        initialize_admin(&client).await;

        let response = client.get(PATH).send().await;

        assert_response(&response, 200, json!({"initialized": true}));
    });
}
