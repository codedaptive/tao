//! `LogFacts`: the facts `cctao state` reports for one log file. Data only, with no behaviour; covered by
//! state_text_tests.rs and state_json_tests.rs.

use super::{LastLine, Seen};

/// A log file: its size, its line count, the size of its older file `<name>.1`, and its last line's `time` and
/// `folder` (None when the file has no line or its last line does not carry both).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LogFacts {
    pub bytes: u64,
    pub lines: u64,
    pub older: Seen<u64>,
    pub last: Option<LastLine>,
}
