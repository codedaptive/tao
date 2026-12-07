//! `base_ids`: the rules `cctao check --base` runs again on the base commit for the comparison.

use engines::RuleRun;
use rules::{Engine, RuleFile, RuleOutcome};

/// In run order, the id of each run in `runs` whose outcome is `Findings` with at least one finding, leaving out the
/// change rules, which judge the change against the base themselves: every run whose engine is `git`, and every id of
/// `report::change_rule_ids(rules)` (ast-grep's count mode). A rule with no finding at head has nothing new to report,
/// so it is not run on the base.
pub(crate) fn base_ids(rules: &RuleFile, runs: &[RuleRun]) -> Vec<String> {
    let change = report::change_rule_ids(rules);
    runs.iter()
        .filter(|run| run.engine != Engine::Git && !change.contains(&run.rule.as_str()))
        .filter(|run| matches!(&run.outcome, RuleOutcome::Findings(found) if !found.is_empty()))
        .map(|run| run.rule.clone())
        .collect()
}
