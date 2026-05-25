use repov::validate;
use serde_json::json;

#[test]
fn valid_data_passes() {
    let schema = json!({
        "type": "object",
        "properties": {
            "name": { "type": "string" },
            "age": { "type": "integer" }
        },
        "required": ["name", "age"]
    });
    let data = json!({ "name": "alice", "age": 30 });
    assert!(validate(&schema, &data).is_ok());
}

#[test]
fn invalid_type_errors_with_field_path() {
    let schema = json!({
        "type": "object",
        "properties": {
            "age": { "type": "integer" }
        },
        "required": ["age"]
    });
    let data = json!({ "age": "thirty" });
    let errors = validate(&schema, &data).expect_err("expected validation errors");
    assert!(
        errors.iter().any(|e| e.contains("age")),
        "expected field path in errors, got: {errors:?}"
    );
}

#[test]
fn missing_required_field_errors() {
    let schema = json!({
        "type": "object",
        "properties": {
            "name": { "type": "string" }
        },
        "required": ["name"]
    });
    let data = json!({});
    let errors = validate(&schema, &data).expect_err("expected validation errors");
    assert!(
        errors.iter().any(|e| e.contains("name")),
        "expected missing field in errors, got: {errors:?}"
    );
}
