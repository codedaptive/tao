//! `unknown_rule_run`: the run of a rule id the rule file does not hold.

use crate::types::RuleRun;
use rules::{Engine, RuleOutcome};

/// `Failed` for rule `id`, no exit code, its stderr saying the rule file holds no such rule; no count and no files.
/// The rule file names no engine for an id it does not hold; Tessera stands in, since a `RuleRun` needs one, and
/// nothing runs for the id.
pub(crate) fn unknown_rule_run(id: &str) -> RuleRun {
    let outcome =
        RuleOutcome::Failed { rule: id.to_string(), engine: Engine::Tessera, code: None, stderr: format!("no rule {id} in the rule file") };
    RuleRun::new(id.to_string(), Engine::Tessera, outcome, None).with_files(Vec::new())
}
