//! `base_rule_file_from_bytes`: the rule file at a `--base` revision, read from the bytes git gave for it.

use super::base_error::BaseError;
use crate::UsageError;
use rules::RuleFile;
use std::path::{Path, PathBuf};

/// `bytes`, the rule file at `path` as committed at `rev`, read and checked with its `folder`. Bytes that are not
/// UTF-8 are a usage error whose fix says to leave `leave` (the flag that asked for the base) out; the file's problems
/// come labelled `<path> (at <rev>)`.
pub(crate) fn base_rule_file_from_bytes(
    bytes: Vec<u8>,
    path: &Path,
    rev: &str,
    folder: &Path,
    leave: &str,
) -> Result<RuleFile, BaseError> {
    let shown = path.file_name().unwrap_or_default().to_string_lossy();
    let text = String::from_utf8(bytes).map_err(|_| {
        BaseError::Usage(UsageError {
            what: format!("{shown} at base '{rev}' is not UTF-8 text"),
            fix: format!("Pass a --base whose {shown} is UTF-8 text, or leave {leave} out."),
        })
    })?;
    RuleFile::parse(&text, folder)
        .map_err(|problems| BaseError::Problems(PathBuf::from(format!("{} (at {rev})", path.display())), problems))
}
