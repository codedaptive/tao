//! `unknown_rule_run`: the run of a rule id the rule file does not hold.

use crate::types::RuleRun;
use rules::{Engine, RuleOutcome};

pub(crate) fn unknown_rule_run(id: &str) -> RuleRun {
    let outcome =
        RuleOutcome::Failed { rule: id.to_string(), engine: Engine::Ting, code: None, stderr: format!("no rule {id} in the rule file"), errors: Vec::new() };
    RuleRun::new(id.to_string(), Engine::Ting, outcome, None).with_files(Vec::new())
}
