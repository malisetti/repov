use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn fixture(name: &str) -> PathBuf {
    fixtures_dir().join(name)
}

fn write_tsv(name: &str, rows: &[(&Path, &Path)]) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tsv");
    fs::create_dir_all(&dir).expect("create tsv dir");
    let path = dir.join(name);
    let mut file = fs::File::create(&path).expect("create tsv");
    for (schema, data) in rows {
        writeln!(file, "{}\t{}", schema.display(), data.display()).expect("write tsv row");
    }
    path
}

fn repov() -> Command {
    Command::cargo_bin("repov").expect("repov binary")
}

#[test]
fn validate_one_valid_file_text_output() {
    let schema = fixture("schema-user.json");
    let data = fixture("user-valid.json");
    let tsv = write_tsv("one-valid.tsv", &[(schema.as_path(), data.as_path())]);

    repov()
        .args(["--format", "text", tsv.to_str().expect("tsv path")])
        .assert()
        .success()
        .stdout(predicate::str::contains("✓"));
}

#[test]
fn validate_one_invalid_type_text_output() {
    let schema = fixture("schema-user.json");
    let data = fixture("user-invalid-type.json");
    let tsv = write_tsv("one-invalid-type.tsv", &[(schema.as_path(), data.as_path())]);

    repov()
        .args(["--format", "text", tsv.to_str().expect("tsv path")])
        .assert()
        .failure()
        .stdout(
            predicate::str::contains("✗")
                .and(predicate::str::contains("expected")),
        );
}

#[test]
fn validate_one_missing_required_text_output() {
    let schema = fixture("schema-user.json");
    let data = fixture("user-missing-required.json");
    let tsv = write_tsv(
        "one-missing-required.tsv",
        &[(schema.as_path(), data.as_path())],
    );

    repov()
        .args(["--format", "text", tsv.to_str().expect("tsv path")])
        .assert()
        .failure()
        .stdout(
            predicate::str::contains("✗")
                .and(predicate::str::contains("required")),
        );
}

#[test]
fn validate_mixed_batch_json_output() {
    let schema = fixture("schema-user.json");
    let valid = fixture("user-valid.json");
    let invalid = fixture("user-invalid-type.json");
    let tsv = write_tsv(
        "mixed.tsv",
        &[
            (schema.as_path(), valid.as_path()),
            (schema.as_path(), invalid.as_path()),
        ],
    );

    let assert = repov()
        .args(["--format", "json", tsv.to_str().expect("tsv path")])
        .assert()
        .failure();

    let stdout = String::from_utf8(assert.get_output().stdout.clone())
        .expect("stdout should be utf-8");
    let parsed: Value = serde_json::from_str(stdout.trim()).expect("json output should parse");
    let array = parsed.as_array().expect("json output should be an array");
    assert_eq!(array.len(), 2);
}
