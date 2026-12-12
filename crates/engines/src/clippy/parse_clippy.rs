use super::{clippy_matches, not_taken};
use crate::printed_start::printed_start;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use procio::Output;
use serde::Deserialize;
use std::path::Path;

/// One JSON line cargo prints; only the fields read here.
#[derive(Deserialize)]
struct Record {
    reason: String,
    message: Option<Message>,
    success: Option<bool>,
}

#[derive(Deserialize)]
struct Message {
    message: String,
    /// cargo always prints it; absent reads as "", which no check treats as a warning.
    #[serde(default)]
    level: String,
    code: Option<Code>,
    spans: Vec<Span>,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

#[derive(Deserialize)]
struct Span {
    file_name: String,
    line_start: u32,
    column_start: u32,
    is_primary: bool,
}

pub fn parse_clippy(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, ParseError> {
    let mut hits = Vec::new();
    let mut finished = None;
    for line in String::from_utf8_lossy(&out.stdout).lines().filter(|line| !line.trim().is_empty()) {
        let record: Record = serde_json::from_str(line).map_err(|_| fail(out, "output is not JSON lines"))?;
        match record.reason.as_str() {
            "build-finished" => finished = Some(record.success == Some(true)),
            "compiler-message" => match record.message {
                Some(message) if message.code.as_ref().is_some_and(|code| not_taken(&code.code, &message.message, check)) => {
                    return Err(ParseError { why: format!("clippy did not take check `{check}` whole: {}", message.message) });
                }
                Some(message) => hits.extend(hit(message, check, cwd, folder).filter(|found| !hits.contains(found))),
                None => {}
            },
            _ => {}
        }
    }
    match finished {
        Some(true) => Ok(hits),
        Some(false) => Err(fail(out, "the build failed")),
        None => Err(fail(out, "no build-finished record")),
    }
}

fn hit(message: Message, check: &str, cwd: &Path, folder: &Path) -> Option<Hit> {
    let code = message.code?.code;
    if !clippy_matches(&code, &message.level, check) {
        return None;
    }
    let what = if check == "warnings" { format!("{code}: {}", message.message) } else { message.message };
    let span = message.spans.into_iter().find(|span| span.is_primary)?;
    Some(Hit {
        path: rel_to_folder(cwd, folder, &span.file_name)?,
        line: Some(span.line_start),
        col: Some(span.column_start),
        what,
    })
}

/// A `ParseError` naming clippy and `what` went wrong, quoting the first 200 bytes of stderr, or of stdout when
/// stderr is empty.
fn fail(out: &Output, what: &str) -> ParseError {
    ParseError { why: format!("clippy: {what}: {:?}", printed_start(out)) }
}
