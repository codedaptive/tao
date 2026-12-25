use super::{clippy_matches, clippy_records, Message, Rejection};
use crate::printed_start::printed_start;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use ports::Output;
use std::path::Path;

pub fn parse_clippy(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, ParseError> {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let records = clippy_records(&stdout, &[check]).map_err(|error| match error {
        Rejection::Output(what) => fail(out, what),
        Rejection::Check(why) => ParseError { why },
        Rejection::FailedBuild(_) => fail(out, "the build failed"),
    })?;
    let mut hits = Vec::new();
    for message in records.into_iter().filter_map(|(_, record)| record.message) {
        hits.extend(hit(message, check, cwd, folder).filter(|found| !hits.contains(found)));
    }
    Ok(hits)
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

fn fail(out: &Output, what: &str) -> ParseError {
    ParseError { why: format!("clippy: {what}: {:?}", printed_start(out)) }
}
