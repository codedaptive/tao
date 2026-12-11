//! `completed_findings`: the findings of one rule whose check run completed, from a check's runs.

use crate::types::CheckedRules;
use rules::{Finding, RuleOutcome};

/// The findings of `rule`'s run in `checked` when its check run completed: a run for it with no `no_files` flag and
/// the outcome `Findings`, an empty list included. None when there is no such run: the rule was settled before its
/// check run (no file to check), its run was settled not available (outcome `NotAvailable`) or refused (outcome
/// `Failed`), or `checked` holds no run for it.
pub(crate) fn completed_findings<'a>(checked: &'a CheckedRules, rule: &str) -> Option<&'a [Finding]> {
    let run = checked.runs.iter().find(|run| run.rule == rule && run.no_files.is_none())?;
    match &run.outcome {
        RuleOutcome::Findings(findings) => Some(findings),
        _ => None,
    }
}
