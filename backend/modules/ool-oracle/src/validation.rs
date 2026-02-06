//! Basic JSON schema validation for oracle messages.
//!
//! Performs lightweight structural validation without a full JSON Schema library.
//! The `message_schema` is expected to be a JSON object with optional `required`
//! and `properties` fields describing the expected shape of message data.

use crate::error::OracleError;

/// Validate that `message_data` conforms to the given `schema`.
///
/// The schema follows a simplified JSON-Schema-like structure:
///
/// ```json
/// {
///   "required": ["field1", "field2"],
///   "properties": {
///     "field1": { "type": "string" },
///     "field2": { "type": "number" }
///   }
/// }
/// ```
///
/// Validation checks:
/// - All fields listed in `required` are present in `message_data`.
/// - For each property defined in `properties`, if the field is present in
///   `message_data`, its JSON type matches the declared type
///   (`string`, `number`, `boolean`, `object`, `array`).
///
/// # Errors
///
/// Returns [`OracleError::SchemaValidationFailed`] if validation fails.
pub fn validate_message_against_schema(
    message_data: &serde_json::Value,
    schema: &serde_json::Value,
) -> Result<(), OracleError> {
    let data_obj = message_data.as_object().ok_or_else(|| {
        OracleError::SchemaValidationFailed("message data must be a JSON object".into())
    })?;

    // Check required fields.
    if let Some(required) = schema.get("required") {
        let required_fields = required.as_array().ok_or_else(|| {
            OracleError::SchemaValidationFailed("schema 'required' must be an array".into())
        })?;

        for field_value in required_fields {
            let field_name = field_value.as_str().ok_or_else(|| {
                OracleError::SchemaValidationFailed(
                    "each entry in 'required' must be a string".into(),
                )
            })?;

            if !data_obj.contains_key(field_name) {
                return Err(OracleError::SchemaValidationFailed(format!(
                    "missing required field: {field_name}"
                )));
            }
        }
    }

    // Check property types.
    if let Some(properties) = schema.get("properties") {
        let props = properties.as_object().ok_or_else(|| {
            OracleError::SchemaValidationFailed("schema 'properties' must be an object".into())
        })?;

        for (field_name, field_schema) in props {
            if let Some(field_value) = data_obj.get(field_name) {
                if let Some(expected_type) = field_schema.get("type").and_then(|t| t.as_str()) {
                    validate_type(field_name, field_value, expected_type)?;
                }
            }
        }
    }

    Ok(())
}

/// Validate that a single value matches the expected JSON type string.
fn validate_type(
    field_name: &str,
    value: &serde_json::Value,
    expected_type: &str,
) -> Result<(), OracleError> {
    let matches = match expected_type {
        "string" => value.is_string(),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "null" => value.is_null(),
        other => {
            return Err(OracleError::SchemaValidationFailed(format!(
                "unknown type '{other}' for field '{field_name}'"
            )));
        }
    };

    if !matches {
        return Err(OracleError::SchemaValidationFailed(format!(
            "field '{field_name}' expected type '{expected_type}', got {}",
            json_type_name(value)
        )));
    }

    Ok(())
}

/// Return a human-readable type name for a JSON value.
fn json_type_name(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "boolean",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}
