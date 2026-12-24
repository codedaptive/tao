use super::messages;
use crate::rel_to_folder::rel_to_folder;
use crate::types::{Hit, ParseError};
use ports::Output;
use std::path::Path;

pub fn parse_mypy(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, ParseError> {
    let stdout = String::from_utf8_lossy(&out.stdout);
    Ok(messages(out, &stdout, &[check])?
        .into_iter()
        .filter(|(_, message)| message.answers(&[check]))
        .filter_map(|(_, message)| {
            Some(Hit {
                path: rel_to_folder(cwd, folder, &message.file)?,
                line: u32::try_from(message.line).ok().filter(|line| *line >= 1),
                col: u32::try_from(message.column).ok().and_then(|column| column.checked_add(1)),
                what: message.message,
            })
        })
        .collect())
}
