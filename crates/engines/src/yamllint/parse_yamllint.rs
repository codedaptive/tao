use super::line_of;
use crate::printed_start::printed_start;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use procio::Output;
use std::path::Path;

/// The hits of rule `check` in `out`, in output order: each stdout line `<path>:<line>:<col>: [<level>] <message>
/// (<rule>)` whose rule is `check`, at `error` or `warning` level alike (the level is the config's, not the finding's
/// worth). Its path, relative to `cwd`, is made relative to `folder` (a file outside `folder` is not a hit); its line
/// and column are kept and its `what` is the message alone. Exit 0 (no error-level finding) and 1 (some) are answers;
/// any other exit (255 for a config yamllint refuses, or a signal) is a `ParseError`. So is any stderr: a base config
/// that cannot be read prints a Python traceback and exits 1, the same code as findings, so stderr is the only sign of
/// it. A line whose rule is `syntax` is a `ParseError` naming its file and line: yamllint could not read that file as
/// YAML, so the check's findings there are incomplete, and a rule is never read partly clean. A line of another shape
/// is a `ParseError` quoting it, whatever the check.
pub fn parse_yamllint(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, ParseError> {
    if !matches!(out.code, Some(0 | 1)) {
        let exit = match out.code {
            Some(code) => format!("exited {code}"),
            None => "was stopped by a signal".to_string(),
        };
        return Err(failed(format!("yamllint {exit}, not 0 or 1: {}", printed_start(out))));
    }
    if !out.stderr.is_empty() {
        return Err(failed(format!("yamllint wrote to stderr: {}", printed_start(out))));
    }
    let mut hits = Vec::new();
    for text in String::from_utf8_lossy(&out.stdout).lines().filter(|text| !text.is_empty()) {
        let found = line_of(text).ok_or_else(|| failed(format!("yamllint printed a line that is not a finding: {text}")))?;
        if found.rule == "syntax" {
            return Err(failed(format!(
                "yamllint could not read {} as YAML at line {}, so its findings there are incomplete: {}",
                found.path, found.line, found.what
            )));
        }
        if found.rule != check {
            continue;
        }
        if let Some(path) = rel_to_folder(cwd, folder, found.path) {
            hits.push(Hit { path, line: Some(found.line), col: Some(found.col), what: found.what.to_string() });
        }
    }
    Ok(hits)
}

fn failed(why: String) -> ParseError {
    ParseError { why }
}
