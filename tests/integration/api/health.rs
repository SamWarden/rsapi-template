use crate::{
    checkers::{assert_response, assert_status},
    fixtures::Suite,
};
use serde_json::{Value, json};

pub fn tests(suite: &mut Suite) {
    for path in ["/health", "/ready"] {
        suite.test(path, move |client| async move {
            let response = client.get(path).send().await;

            assert_response(&response, 200, json!({"status":"ok"}));
        });
    }

    for path in ["/api/v1/health", "/api/v1/ready"] {
        suite.test(path, move |client| async move {
            let response = client.get(path).send().await;

            assert_status(&response, 404);
        });
    }

    suite.test("openapi_operations", |client| async move {
        let response = client.get("/api-docs/openapi.json").send().await;

        assert_status(&response, 200);
        let paths = response.body["paths"].as_object().unwrap();
        let mut count = 0;
        for (path, item) in paths {
            for (method, operation) in item.as_object().unwrap() {
                count += 1;
                for (status, response) in operation["responses"].as_object().unwrap() {
                    assert!(
                        response["description"].is_string(),
                        "Missing response description for {method} {path} {status}"
                    );
                }
            }
        }
        assert_eq!(count, 17);
    });

    suite.test("openapi_references_resolve", |client| async move {
        let response = client.get("/api-docs/openapi.json").send().await;

        assert_status(&response, 200);
        validate_refs(&response.body, &response.body);
    });
}

fn validate_refs(node: &Value, root: &Value) {
    match node {
        Value::Object(map) => {
            if let Some(reference) = map.get("$ref") {
                let path = reference.as_str().unwrap().strip_prefix('#').unwrap();
                assert!(root.pointer(path).is_some(), "Missing {path}");
            }
            for value in map.values() {
                validate_refs(value, root);
            }
        }
        Value::Array(values) => {
            for value in values {
                validate_refs(value, root);
            }
        }
        _ => {}
    }
}
