use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

pub const UUID: &str = "<uuid>";
pub const DATE_TIME: &str = "<rfc3339>";
pub const MESSAGE: &str = "<nonempty message>";

#[track_caller]
pub fn assert_json(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Object(values), Value::Object(fields)) => {
            for (key, field) in fields {
                let Some(value) = values.get(key) else {
                    panic!("Missing field {path}.{key}");
                };
                assert_json(value, field, &format!("{path}.{key}"));
            }
            for key in values.keys() {
                assert!(fields.contains_key(key), "Unexpected field {path}.{key}");
            }
        }
        (Value::Array(values), Value::Array(fields)) => {
            assert_eq!(values.len(), fields.len(), "Array length at {path}");
            for (i, (value, field)) in values.iter().zip(fields).enumerate() {
                assert_json(value, field, &format!("{path}[{i}]"));
            }
        }
        (Value::String(value), Value::String(field)) => {
            let matches = match field.as_str() {
                UUID => Uuid::parse_str(value).is_ok(),
                DATE_TIME => OffsetDateTime::parse(value, &Rfc3339).is_ok(),
                MESSAGE => !value.trim().is_empty(),
                _ => value == field,
            };
            assert!(matches, "{path}: expected {field:?}, got {value:?}");
        }
        _ => assert_eq!(actual, expected, "Response mismatch at {path}"),
    }
}
