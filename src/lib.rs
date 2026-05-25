pub mod parser;
pub mod reporter;
pub mod validator;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use parser::parse_file;
pub use reporter::{report, ValidationResult};
pub use validator::validate;

#[derive(Debug, Clone)]
pub struct ValidationJob {
    pub schema_path: PathBuf,
    pub data_path: PathBuf,
}

pub fn parse_tsv(path: &Path) -> io::Result<Vec<ValidationJob>> {
    let content = fs::read_to_string(path)?;
    let mut jobs = Vec::new();

    for (line_no, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() != 2 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "line {}: expected schema and data paths separated by tab",
                    line_no + 1
                ),
            ));
        }

        jobs.push(ValidationJob {
            schema_path: PathBuf::from(parts[0]),
            data_path: PathBuf::from(parts[1]),
        });
    }

    Ok(jobs)
}

pub fn label_for_path(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| path.display().to_string())
}
