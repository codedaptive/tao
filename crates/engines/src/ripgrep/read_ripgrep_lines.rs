use super::{ripgrep_text, RipgrepLines};
use crate::types::ParseError;
use procio::Output;
use rules::RelPath;
use serde_json::Value;

pub(crate) fn read_ripgrep_lines(out: &Output) -> Result<RipgrepLines, ParseError> {
    if !matches!(out.code, Some(0 | 1)) {
        return Err(ParseError { why: "ripgrep did not exit 0 or 1".to_string() });
    }
    let mut lines = RipgrepLines::default();
    let stdout = std::str::from_utf8(&out.stdout).map_err(|err| ParseError { why: format!("ripgrep: {err}") })?;
    for line in stdout.lines().filter(|line| !line.is_empty()) {
        let record: Value = serde_json::from_str(line).map_err(|err| ParseError { why: format!("ripgrep: {err}") })?;
        let unreadable = || ParseError { why: format!("invalid ripgrep record: {}", line.chars().take(100).collect::<String>()) };
        let data = &record["data"];
        let path = || ripgrep_text(&data["path"]).map(|text| RelPath::new(&text)).ok_or_else(unreadable);
        match record["type"].as_str().ok_or_else(unreadable)? {
            "match" => lines.matched.push((
                path()?,
                data["line_number"].as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(unreadable)?,
                ripgrep_text(&data["lines"]).ok_or_else(unreadable)?,
            )),
            "end" => {
                let path = path()?;
                if !data["binary_offset"].is_null() {
                    lines.matched.retain(|(file, _, _)| file != &path);
                    lines.binary.push(path);
                }
            }
            _ => {}
        }
    }
    Ok(lines)
}
