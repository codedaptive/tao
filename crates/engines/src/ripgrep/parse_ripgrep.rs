use super::read_ripgrep_lines;
use crate::types::{Hit, ParseError};
use procio::Output;
use std::path::Path;

pub fn parse_ripgrep(out: &Output, check: &str, _: &Path, _: &Path) -> Result<Vec<Hit>, ParseError> {
    Ok(read_ripgrep_lines(out)?.matched.into_iter().map(|matched| {
        let text = matched.text;
        let line = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(&text);
        Hit {
            path: matched.path,
            line: Some(matched.line),
            col: None,
            what: format!("matches {check}: {}", line.chars().take(200).collect::<String>()),
        }
    }).collect())
}
