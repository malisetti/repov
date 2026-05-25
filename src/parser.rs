use anyhow::Context;
use std::fs;
use std::path::Path;

pub fn parse_file(path: &Path) -> anyhow::Result<serde_json::Value> {
    let contents = fs::read_to_string(path).with_context(|| {
        format!("failed to read JSON file {}", path.display())
    })?;

    if contents.trim().is_empty() {
        return Ok(serde_json::Value::Null);
    }

    serde_json::from_str(&contents).with_context(|| {
        format!("failed to parse JSON from {}", path.display())
    })
}
