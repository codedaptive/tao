//! `ruff_runs_failed`: a check's ruff runs failed with the why when the settings-silenced count cannot be made.

use engines::RuleRun;
use rules::{Engine, RuleOutcome};

/// `runs` with each ruff run whose check run completed (findings, and not `no_files`) made `Failed` with no code and
/// `why` as its stderr, its findings dropped (SPEC-engine-settings, "A count that cannot be made"); every other run
/// unchanged, in order.
pub(crate) fn ruff_runs_failed(runs: Vec<RuleRun>, why: &str) -> Vec<RuleRun> {
    runs.into_iter()
        .map(|mut run| {
            if run.engine == Engine::Ruff && run.no_files.is_none() && matches!(run.outcome, RuleOutcome::Findings(_)) {
                let stderr = why.to_string();
                run.outcome = RuleOutcome::Failed { rule: run.rule.clone(), engine: run.engine, code: None, stderr };
            }
            run
        })
        .collect()
}
