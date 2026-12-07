//! `base_compared`: the base commit's run of the compared rules merged into the head's outcomes.

use engines::RuleRun;
use report::Oid;
use rules::{Finding, RuleOutcome};

/// Merges `base_runs`, the base commit `base`'s runs of the compared rules, into `outcomes`, the head's (rule id,
/// outcome) pairs. Returns the outcomes, the base findings (each base run's `Findings`, in run order) and whether any
/// rule failed on the base. A base run that is `Failed` or `NotAvailable` replaces its rule's head outcome with
/// `Failed`, no code and the stderr `on the base <base commit id>: <the base run's stderr or why>`, so the rule is
/// never compared against nothing and its head findings are dropped. A base run for an id not among `outcomes` is
/// ignored, findings and all.
pub(crate) fn base_compared(
    mut outcomes: Vec<(String, RuleOutcome)>,
    base_runs: Vec<RuleRun>,
    base: &Oid,
) -> (Vec<(String, RuleOutcome)>, Vec<Finding>, bool) {
    let (mut base_findings, mut failed) = (Vec::new(), false);
    for run in base_runs {
        let Some(at) = outcomes.iter().position(|(id, _)| *id == run.rule) else {
            continue;
        };
        let why = match run.outcome {
            RuleOutcome::Findings(found) => {
                base_findings.extend(found);
                continue;
            }
            RuleOutcome::Failed { stderr, .. } => stderr,
            RuleOutcome::NotAvailable { why, .. } => why,
        };
        let stderr = format!("on the base {}: {why}", base.as_str());
        outcomes[at].1 = RuleOutcome::Failed { rule: run.rule, engine: run.engine, code: None, stderr };
        failed = true;
    }
    (outcomes, base_findings, failed)
}
