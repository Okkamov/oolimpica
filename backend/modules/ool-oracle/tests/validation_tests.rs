//! Tests for the oracle schema validation logic.

use ool_oracle::error::OracleError;
use ool_oracle::validation::validate_message_against_schema;
use serde_json::json;

#[test]
fn valid_message_passes_schema_check() {
    let schema = json!({
        "required": ["name", "score"],
        "properties": {
            "name": { "type": "string" },
            "score": { "type": "number" }
        }
    });

    let data = json!({
        "name": "Alice",
        "score": 42
    });

    let result = validate_message_against_schema(&data, &schema);
    assert!(result.is_ok(), "expected Ok, got {result:?}");
}

#[test]
fn missing_required_field_fails() {
    let schema = json!({
        "required": ["name", "score"],
        "properties": {
            "name": { "type": "string" },
            "score": { "type": "number" }
        }
    });

    // Missing "score" field.
    let data = json!({
        "name": "Alice"
    });

    let result = validate_message_against_schema(&data, &schema);
    assert!(result.is_err());

    let err = result.unwrap_err();
    assert!(
        matches!(&err, OracleError::SchemaValidationFailed(msg) if msg.contains("score")),
        "expected SchemaValidationFailed mentioning 'score', got {err:?}"
    );
}

#[test]
fn wrong_type_fails() {
    let schema = json!({
        "required": ["name"],
        "properties": {
            "name": { "type": "string" }
        }
    });

    // "name" is a number instead of a string.
    let data = json!({
        "name": 123
    });

    let result = validate_message_against_schema(&data, &schema);
    assert!(result.is_err());

    let err = result.unwrap_err();
    assert!(
        matches!(&err, OracleError::SchemaValidationFailed(msg) if msg.contains("name")),
        "expected SchemaValidationFailed mentioning 'name', got {err:?}"
    );
}

#[test]
fn extra_fields_are_allowed() {
    let schema = json!({
        "required": ["name"],
        "properties": {
            "name": { "type": "string" }
        }
    });

    let data = json!({
        "name": "Bob",
        "extra": true
    });

    let result = validate_message_against_schema(&data, &schema);
    assert!(result.is_ok(), "extra fields should not cause failure");
}

#[test]
fn empty_schema_accepts_any_object() {
    let schema = json!({});
    let data = json!({"anything": "goes"});

    let result = validate_message_against_schema(&data, &schema);
    assert!(result.is_ok());
}

#[test]
fn non_object_data_fails() {
    let schema = json!({
        "required": ["x"],
        "properties": { "x": { "type": "string" } }
    });

    let data = json!("just a string");

    let result = validate_message_against_schema(&data, &schema);
    assert!(result.is_err());

    let err = result.unwrap_err();
    assert!(
        matches!(&err, OracleError::SchemaValidationFailed(msg) if msg.contains("object")),
        "expected error about data not being an object, got {err:?}"
    );
}

#[test]
fn boolean_type_validation() {
    let schema = json!({
        "required": ["flag"],
        "properties": {
            "flag": { "type": "boolean" }
        }
    });

    let valid = json!({"flag": true});
    assert!(validate_message_against_schema(&valid, &schema).is_ok());

    let invalid = json!({"flag": "yes"});
    assert!(validate_message_against_schema(&invalid, &schema).is_err());
}

#[test]
fn array_type_validation() {
    let schema = json!({
        "required": ["items"],
        "properties": {
            "items": { "type": "array" }
        }
    });

    let valid = json!({"items": [1, 2, 3]});
    assert!(validate_message_against_schema(&valid, &schema).is_ok());

    let invalid = json!({"items": "not an array"});
    assert!(validate_message_against_schema(&invalid, &schema).is_err());
}

#[test]
fn object_type_validation() {
    let schema = json!({
        "required": ["metadata"],
        "properties": {
            "metadata": { "type": "object" }
        }
    });

    let valid = json!({"metadata": {"key": "value"}});
    assert!(validate_message_against_schema(&valid, &schema).is_ok());

    let invalid = json!({"metadata": 42});
    assert!(validate_message_against_schema(&invalid, &schema).is_err());
}
