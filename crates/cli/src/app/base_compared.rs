//! `base_compared`: the base commit's run of the compared rules merged into the head's outcomes.

use engines::RuleRun;
use report::Oid;
use rules::{Finding, RuleOutcome};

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
        let (why, mut errors) = match run.outcome {
            RuleOutcome::Findings(found) => {
                base_findings.extend(found);
                continue;
            }
            RuleOutcome::Failed { stderr, errors, .. } => (stderr, errors),
            RuleOutcome::NotAvailable { why, .. } => (why, Vec::new()),
        };
        if !errors.is_empty() {
            errors.insert(0, format!("on the base {}:", base.as_str()));
        }
        let stderr = format!("on the base {}: {why}", base.as_str());
        outcomes[at].1 = RuleOutcome::Failed { rule: run.rule, engine: run.engine, code: None, stderr, errors };
        failed = true;
    }
    (outcomes, base_findings, failed)
}
