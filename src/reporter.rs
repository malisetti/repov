use anyhow::{bail, Result};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationResult {
    pub path: String,
    pub passed: bool,
    pub errors: Vec<String>,
}

pub fn report(format: &str, results: &[ValidationResult]) -> Result<()> {
    match format {
        "text" => {
            print!("{}", format_text_output(results));
            finish(results)
        }
        "json" => {
            println!("{}", format_json_output(results)?);
            finish(results)
        }
        other => bail!("unsupported report format: {other}"),
    }
}

pub fn format_text_output(results: &[ValidationResult]) -> String {
    let mut out = String::new();
    for r in results {
        if r.passed {
            out.push_str(&format!("✓ {}\n", r.path));
        } else {
            out.push_str(&format!("✗ {}: {}\n", r.path, r.errors.join(", ")));
        }
    }
    out
}

pub fn format_json_output(results: &[ValidationResult]) -> Result<String> {
    Ok(serde_json::to_string(results)?)
}

fn finish(results: &[ValidationResult]) -> Result<()> {
    let failed = results.iter().filter(|r| !r.passed).count();
    if failed > 0 {
        bail!("{failed} validation(s) failed");
    }
    Ok(())
}
