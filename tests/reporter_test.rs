mod reporter {
    include!("../src/reporter.rs");
}

use reporter::{format_json_output, format_text_output, report, ValidationResult};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ValidationResultParsed {
    path: String,
    passed: bool,
    errors: Vec<String>,
}

#[test]
fn text_format_all_pass_output() {
    let results = vec![
        ValidationResult {
            path: "a.json".into(),
            passed: true,
            errors: vec![],
        },
        ValidationResult {
            path: "b.json".into(),
            passed: true,
            errors: vec![],
        },
    ];
    let out = format_text_output(&results);
    assert!(out.contains("✓ a.json"));
    assert!(out.contains("✓ b.json"));
    assert!(!out.contains('✗'));
    assert!(report("text", &results).is_ok());
}

#[test]
fn text_format_with_errors() {
    let results = vec![
        ValidationResult {
            path: "good.json".into(),
            passed: true,
            errors: vec![],
        },
        ValidationResult {
            path: "bad.json".into(),
            passed: false,
            errors: vec!["missing field".into(), "type mismatch".into()],
        },
    ];
    let out = format_text_output(&results);
    assert!(out.contains("✓ good.json"));
    assert!(out.contains("✗ bad.json: missing field, type mismatch"));
    assert!(report("text", &results).is_err());
}

#[test]
fn json_format_round_trip() {
    let results = vec![
        ValidationResult {
            path: "x.json".into(),
            passed: true,
            errors: vec![],
        },
        ValidationResult {
            path: "y.json".into(),
            passed: false,
            errors: vec!["err".into()],
        },
    ];
    let json = format_json_output(&results).expect("json");
    let parsed: Vec<ValidationResultParsed> = serde_json::from_str(&json).expect("parse");
    assert_eq!(parsed.len(), results.len());
    assert_eq!(parsed[0].path, "x.json");
    assert!(parsed[0].passed);
    assert_eq!(parsed[1].path, "y.json");
    assert!(!parsed[1].passed);
    assert_eq!(parsed[1].errors, vec!["err"]);
    assert!(report("json", &results).is_err());
}
