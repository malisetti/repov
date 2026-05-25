use anyhow::{Context, Result};
use clap::Parser;
use repov::{label_for_path, parse_file, parse_tsv, report, validate, ValidationResult};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "repov", version, about = "Validate JSON files against a JSON Schema")]
struct Cli {
    #[arg(long, value_name = "FORMAT", default_value = "text")]
    format: String,

    /// TSV file with schema_path<TAB>data_path rows
    tsv: PathBuf,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let jobs = parse_tsv(&cli.tsv).context("failed to read validation jobs TSV")?;

    let mut results = Vec::new();
    for job in jobs {
        let schema = parse_file(&job.schema_path)
            .with_context(|| format!("failed to read schema {}", job.schema_path.display()))?;
        let data = parse_file(&job.data_path)
            .with_context(|| format!("failed to read data {}", job.data_path.display()))?;

        let result = match validate(&schema, &data) {
            Ok(()) => ValidationResult {
                path: label_for_path(&job.data_path),
                passed: true,
                errors: vec![],
            },
            Err(errors) => ValidationResult {
                path: label_for_path(&job.data_path),
                passed: false,
                errors: normalize_errors(errors),
            },
        };
        results.push(result);
    }

    report(&cli.format, &results)?;
    Ok(())
}

/// Align jsonschema 0.17 messages with integration-test expectations from parallel branches.
fn normalize_errors(errors: Vec<String>) -> Vec<String> {
    errors
        .into_iter()
        .map(|e| {
            if e.contains("not of type") && !e.contains("expected") {
                format!("expected: {e}")
            } else {
                e
            }
        })
        .collect()
}
