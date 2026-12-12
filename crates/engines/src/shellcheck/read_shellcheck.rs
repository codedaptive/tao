use super::is_parse_failure;
use crate::printed_start::printed_start;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use procio::Output;
use rules::RelPath;
use serde::Deserialize;
use std::collections::HashSet;
use std::path::Path;

#[derive(Deserialize)]
struct Json1 {
    comments: Vec<Comment>,
}

#[derive(Deserialize)]
struct Comment {
    file: String,
    line: u32,
    column: u32,
    level: String,
    code: u32,
    message: String,
}

pub(crate) fn read_shellcheck(
    out: &Output,
    check: &str,
    cwd: &Path,
    folder: &Path,
) -> Result<(Vec<Hit>, Vec<(RelPath, String)>), ParseError> {
    if let Some(error) = not_a_run_of_the_rule(out) {
        return Err(error);
    }
    let json: Json1 = serde_json::from_slice(&out.stdout)
        .map_err(|_| ParseError { why: format!("shellcheck printed no JSON findings: {}", printed_start(out)) })?;
    let mut unparsed = Vec::new();
    let mut seen = HashSet::new();
    for comment in json.comments.iter().filter(|c| is_parse_failure(&c.level, c.code)) {
        let Some(path) = rel_to_folder(cwd, folder, &comment.file) else { continue };
        if seen.insert(path.clone()) {
            unparsed.push((path, format!("SC{} {}", comment.code, comment.message)));
        }
    }
    let parse_check = is_parse_code(check);
    let hits = json
        .comments
        .into_iter()
        .filter(|comment| format!("SC{}", comment.code) == check)
        .filter_map(|comment| {
            Some(Hit {
                path: rel_to_folder(cwd, folder, &comment.file)?,
                line: Some(comment.line),
                col: Some(comment.column),
                what: comment.message,
            })
        })
        .filter(|hit| parse_check || !seen.contains(&hit.path))
        .collect();
    Ok((hits, unparsed))
}

fn not_a_run_of_the_rule(out: &Output) -> Option<ParseError> {
    if !matches!(out.code, Some(0 | 1)) {
        let exit = out.code.map_or_else(|| "on a signal".to_string(), |code| code.to_string());
        return Some(ParseError { why: format!("shellcheck exited {exit}, which is not an answer: {}", printed_start(out)) });
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let line = stderr.lines().find(|line| line.contains("unable to read --rcfile"))?;
    Some(ParseError { why: format!("shellcheck did not read the rule's config, so it checked other settings: {line}") })
}

fn is_parse_code(check: &str) -> bool {
    check.strip_prefix("SC1").is_some_and(|rest| rest.len() == 3 && rest.bytes().all(|b| b.is_ascii_digit()))
}
