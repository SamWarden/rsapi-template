use super::types::{MESSAGE, assert_json};
use crate::{dto::ErrorCode, fixtures::Response};
use serde_json::{Value, json};

#[track_caller]
pub fn assert_status(response: &Response, status: u16) {
    assert_eq!(
        response.status, status,
        "Response body: {:#}",
        response.body
    );
}

#[track_caller]
pub fn assert_response(response: &Response, status: u16, expected: Value) {
    assert_status(response, status);
    assert_json(&response.body, &expected, "$");
}

#[track_caller]
pub fn assert_error_response(response: &Response, status: u16, code: ErrorCode) {
    assert_response(
        response,
        status,
        json!({"code": code, "message": MESSAGE, "data": null}),
    );
}
