use super::{NotAvailableCause, Skipped, Uncertain};
use rules::{Engine, RelPath, RuleOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRun {
    pub rule: String,
    pub engine: Engine,
    pub outcome: RuleOutcome,
    pub raw_chars: Option<usize>,
    pub no_files: Option<String>,
    pub not_available_cause: Option<NotAvailableCause>,
    pub files: Option<Vec<RelPath>>,
    pub skipped: Vec<Skipped>,
    pub uncertain: Vec<Uncertain>,
    pub reads: Option<Vec<RelPath>>,
}
