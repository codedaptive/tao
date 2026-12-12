use super::fields_of;
use crate::printed_start::printed_start;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use procio::Output;
use std::path::Path;

pub(crate) fn parse_dart(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, ParseError> {
    if !matches!(out.code, Some(0 | 2 | 3)) {
        let exit = match out.code {
            Some(code) => format!("exited {code}"),
            None => "was stopped by a signal".to_string(),
        };
        return Err(failed(format!("dart analyze {exit}, not 0, 2 or 3: {}", printed_start(out))));
    }
    let mut hits = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines().filter(|line| !line.is_empty()) {
        let not_a_diagnostic = || failed(format!("dart analyze printed a line that is not a diagnostic: {line}"));
        let fields = fields_of(line);
        let [_, _, code, path, number, col, _, what] = &fields[..] else {
            return Err(not_a_diagnostic());
        };
        let (Ok(number), Ok(col)) = (number.parse(), col.parse()) else {
            return Err(not_a_diagnostic());
        };
        if !code.eq_ignore_ascii_case(check) {
            continue;
        }
        if let Some(path) = rel_to_folder(cwd, folder, path) {
            hits.push(Hit { path, line: Some(number), col: Some(col), what: what.clone() });
        }
    }
    Ok(hits)
}

fn failed(why: String) -> ParseError {
    ParseError { why }
}
