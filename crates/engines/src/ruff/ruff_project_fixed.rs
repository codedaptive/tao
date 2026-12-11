//! `ruff_project_fixed`: the findings of the project rule with their code moved from the message to the fix.

use super::RUFF_PROJECT;
use crate::types::RuleRun;
use rules::{Finding, RuleOutcome};

/// `run` with each finding of rule `ruff-project` split: its `what` arrives as "<CODE> <message>" (one rule reports
/// many codes, so the reader puts the code first), and becomes the message, with the fix's `<code>` replaced by CODE.
/// A `what` with no space is left as it is. Any other rule's run, and an outcome other than findings, is unchanged.
pub(crate) fn ruff_project_fixed(mut run: RuleRun) -> RuleRun {
    if run.rule != RUFF_PROJECT {
        return run;
    }
    if let RuleOutcome::Findings(findings) = run.outcome {
        run.outcome = RuleOutcome::Findings(findings.into_iter().map(fixed).collect());
    }
    run
}

/// One finding with its leading code moved into the fix.
fn fixed(finding: Finding) -> Finding {
    let Some((code, message)) = finding.what.split_once(' ') else { return finding };
    Finding { fix: finding.fix.replace("<code>", code), what: message.to_string(), ..finding }
}
