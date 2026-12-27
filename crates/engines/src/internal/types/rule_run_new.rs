use super::RuleRun;
use rules::{Engine, RuleOutcome};

impl RuleRun {
    pub fn new(rule: String, engine: Engine, outcome: RuleOutcome, raw_chars: Option<usize>) -> Self {
        Self { rule, engine, outcome, raw_chars, no_files: None, not_available_cause: None, files: None, skipped: Vec::new(), uncertain: Vec::new(), reads: None }
    }
}
