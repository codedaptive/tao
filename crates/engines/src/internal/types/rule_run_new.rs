//! `RuleRun::new`: a rule run from its outcome and count, with no `no_files` flag, no not-available cause and no files.

use super::RuleRun;
use rules::{Engine, RuleOutcome};

impl RuleRun {
    /// The run of rule `rule` on `engine` that came to `outcome`, its check run having printed `raw_chars` characters
    /// (`None` when no counted run was made; see `RuleRun::raw_chars`). `no_files` is `None`: a rule that ran nothing
    /// because no file it checks exists is flagged with `with_no_files`. `not_available_cause` is `None`: a
    /// not-available run is given its cause with `with_cause`. `files` is `None` (not known): the files its check run
    /// checked are set with `with_files`.
    pub fn new(rule: String, engine: Engine, outcome: RuleOutcome, raw_chars: Option<usize>) -> Self {
        Self { rule, engine, outcome, raw_chars, no_files: None, not_available_cause: None, files: None }
    }
}
