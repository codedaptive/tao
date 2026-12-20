use super::{Diagnostic, check_exit, read_diagnostic};
use crate::types::ParseError;
use procio::Output;

pub(crate) fn dart_diagnostics<'a>(out: &Output, stdout: &'a str) -> Result<Vec<(&'a str, Diagnostic)>, ParseError> {
    check_exit(out)?;
    let mut diagnostics = Vec::new();
    for line in stdout.split_inclusive('\n') {
        let Some(text) = line.lines().next().filter(|text| !text.is_empty()) else { continue };
        let diagnostic = read_diagnostic(text).ok_or_else(|| ParseError {
            why: format!("dart analyze printed a line that is not a diagnostic: {text}"),
        })?;
        diagnostics.push((line, diagnostic));
    }
    Ok(diagnostics)
}
