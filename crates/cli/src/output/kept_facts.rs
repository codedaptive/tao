use super::{Entry, KeysFacts, LogFacts};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeptFacts {
    pub folder: Entry<()>,
    pub recording: bool,
    pub config: Entry<()>,
    pub overrides: Result<Vec<String>, String>,
    pub savings: Entry<LogFacts>,
    pub telemetry: Entry<Vec<Entry<LogFacts>>>,
    pub sessions: Entry<KeysFacts>,
    pub installed: Entry<u64>,
    pub imports: Entry<LogFacts>,
}
