use repov::parser::*;
use std::path::PathBuf;

fn temp_json_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "repov-parser-test-{}-{}",
        std::process::id(),
        name
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir.join(name)
}

#[test]
fn parses_valid_json() {
    let path = temp_json_path("valid.json");
    std::fs::write(&path, r#"{"name":"alice","count":2}"#).expect("write file");
    let value = parse_file(&path).expect("parse valid JSON");
    assert_eq!(value["name"], "alice");
    assert_eq!(value["count"], 2);
}

#[test]
fn errors_on_missing_file() {
    let path = temp_json_path("does-not-exist.json");
    let err = parse_file(&path).unwrap_err();
    let message = format!("{err:#}");
    assert!(
        message.contains("does-not-exist.json") || message.contains(&path.display().to_string()),
        "expected path in error, got: {message}"
    );
}

#[test]
fn errors_on_invalid_json() {
    let path = temp_json_path("invalid.json");
    std::fs::write(&path, "{ not valid json }").expect("write file");
    let err = parse_file(&path).unwrap_err();
    let message = format!("{err:#}");
    assert!(
        message.contains("invalid.json") || message.contains(&path.display().to_string()),
        "expected path in error, got: {message}"
    );
}

#[test]
fn empty_file_returns_null() {
    let path = temp_json_path("empty.json");
    std::fs::write(&path, "").expect("write file");
    let value = parse_file(&path).expect("parse empty file");
    assert!(value.is_null());
}
