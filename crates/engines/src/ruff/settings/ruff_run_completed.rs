use super::completed_findings;
use crate::types::CheckedRules;
use rules::Engine;

pub fn ruff_run_completed(checked: &CheckedRules) -> bool {
    checked.runs.iter().any(|run| run.engine == Engine::Ruff && completed_findings(checked, &run.rule).is_some())
}
