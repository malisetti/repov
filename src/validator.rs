use jsonschema::{Draft, JSONSchema};

/// Validate `data` against `schema`. Returns `Ok(())` on success or a list of
/// human-readable error strings on failure.
pub fn validate(schema: &serde_json::Value, data: &serde_json::Value) -> Result<(), Vec<String>> {
    let compiled = JSONSchema::options()
        .with_draft(Draft::Draft7)
        .compile(schema)
        .map_err(|e| vec![format!("invalid schema: {e}")])?;

    if compiled.is_valid(data) {
        return Ok(());
    }

    let errors: Vec<String> = compiled
        .validate(data)
        .expect_err("validation failed after is_valid returned false")
        .map(format_validation_error)
        .collect();

    Err(errors)
}

fn format_validation_error(error: jsonschema::ValidationError<'_>) -> String {
    let path = error.instance_path.to_string();
    let location = if path.is_empty() {
        "$".to_string()
    } else {
        format!("$.{path}")
    };
    format!("{location}: {}", error)
}
