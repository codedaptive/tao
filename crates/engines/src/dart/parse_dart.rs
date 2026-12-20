use super::dart_diagnostics;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use procio::Output;
use std::path::Path;

pub(crate) fn parse_dart(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, ParseError> {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut hits = Vec::new();
    for (_, d) in dart_diagnostics(out, &stdout)? {
        if !d.code.eq_ignore_ascii_case(check) {
            continue;
        }
        if let Some(path) = rel_to_folder(cwd, folder, &d.path) {
            hits.push(Hit { path, line: Some(d.number), col: Some(d.col), what: d.what });
        }
    }
    Ok(hits)
}
