//! `KeptFacts`: what is kept under one home folder, as `cctao state` reports it. Data only, with no behaviour; covered
//! by state_text_tests.rs and state_json_tests.rs.

use super::{Entry, KeysFacts, LogFacts};

/// Everything under one home folder: the state folder (its facts are only whether it is there), whether `cctao check`
/// records, the config file (`NotRead` carries why it is ignored), the savings log, the telemetry folder and its
/// files (one per repository, by name), the sessions folder, the install record (its size) and the import record
/// `imports.jsonl`, read as a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeptFacts {
    pub folder: Entry<()>,
    pub recording: bool,
    pub config: Entry<()>,
    pub savings: Entry<LogFacts>,
    pub telemetry: Entry<Vec<Entry<LogFacts>>>,
    pub sessions: Entry<KeysFacts>,
    pub installed: Entry<u64>,
    pub imports: Entry<LogFacts>,
}
