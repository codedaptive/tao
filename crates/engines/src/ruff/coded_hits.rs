//! `coded_hits`: ruff's JSON output, read into hits with the code each was reported under.

use crate::printed_start::printed_start;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use procio::Output;
use serde::Deserialize;
use std::path::Path;

/// One diagnostic as `ruff check --output-format json` prints it; other fields (fix, url, end_location) are not read.
#[derive(Deserialize)]
struct Diagnostic {
    /// Null for a diagnostic that is no rule's, such as a syntax error in some ruff versions; it has no code to report.
    code: Option<String>,
    filename: String,
    location: Location,
    message: String,
}

/// Where a diagnostic starts: ruff's row and column, both 1-based.
#[derive(Deserialize)]
struct Location {
    row: u32,
    column: u32,
}

/// Each diagnostic in `out` as its code and its hit, in output order. stdout is one JSON array of diagnostics; any
/// exit code with such stdout is an answer (ruff exits 1 when it finds any). `cwd` is where ruff ran and `folder` the
/// rule file's folder, both canonical. A diagnostic with no code, or in a file outside `folder`, is left out. stdout
/// that is not that array is a `ParseError` quoting the first 200 bytes of stderr, or of stdout when stderr is empty.
/// The one reading of ruff's JSON: `parse_ruff` keeps a rule's codes from it, and the project rule reads its codes.
pub(crate) fn coded_hits(out: &Output, cwd: &Path, folder: &Path) -> Result<Vec<(String, Hit)>, ParseError> {
    let diagnostics: Vec<Diagnostic> = serde_json::from_slice(&out.stdout)
        .map_err(|_| ParseError { why: format!("ruff printed no JSON findings: {}", printed_start(out)) })?;
    Ok(diagnostics
        .into_iter()
        .filter_map(|diagnostic| {
            let hit = Hit {
                path: rel_to_folder(cwd, folder, &diagnostic.filename)?,
                line: Some(diagnostic.location.row),
                col: Some(diagnostic.location.column),
                what: diagnostic.message,
            };
            Some((diagnostic.code?, hit))
        })
        .collect())
}
