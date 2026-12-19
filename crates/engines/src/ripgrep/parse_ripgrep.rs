use super::ripgrep_text;
use crate::types::{Hit, ParseError};
use procio::Output;
use rules::RelPath;
use serde_json::Value;
use std::path::Path;

pub fn parse_ripgrep(out: &Output, check: &str, _: &Path, _: &Path) -> Result<Vec<Hit>, ParseError> {
    if !matches!(out.code, Some(0 | 1)) {
        return Err(ParseError { why: "ripgrep did not exit 0 or 1".to_string() });
    }
    let mut hits = Vec::new();
    let stdout = std::str::from_utf8(&out.stdout).map_err(|err| ParseError { why: format!("ripgrep: {err}") })?;
    for line in stdout.lines().filter(|line| !line.is_empty()) {
        let record: Value = serde_json::from_str(line).map_err(|err| ParseError { why: format!("ripgrep: {err}") })?;
        let unreadable = || ParseError { why: format!("invalid ripgrep record: {}", line.chars().take(100).collect::<String>()) };
        let data = &record["data"];
        match record["type"].as_str().ok_or_else(unreadable)? {
            "match" => hits.push(match_hit(data, check).ok_or_else(unreadable)?),
            "end" => {
                let path = RelPath::new(&ripgrep_text(&data["path"]).ok_or_else(unreadable)?);
                if !data["binary_offset"].is_null() {
                    hits.retain(|hit| hit.path != path);
                }
            }
            _ => {}
        }
    }
    Ok(hits)
}

fn match_hit(data: &Value, check: &str) -> Option<Hit> {
    let text = ripgrep_text(&data["lines"])?;
    let line = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(&text);
    Some(Hit {
        path: RelPath::new(&ripgrep_text(&data["path"])?),
        line: Some(u32::try_from(data["line_number"].as_u64()?).ok()?),
        col: None,
        what: format!("matches {check}: {}", line.chars().take(200).collect::<String>()),
    })
}
