//! `check_report`: `cctao check`'s report of the head's runs, in the mode `--base` and `--added-lines` choose.

use super::base_compared::base_compared;
use super::base_ids::base_ids;
use super::CheckWorld;
use engines::RuleRun;
use report::{ApprovalCheck, Oid, Report, ReportError};
use rules::{RelPath, RuleFile};
use std::path::Path;

/// The report of `runs`, the head's runs of `rules` in the folder and paths of `head` (the `repo` and `only` the head
/// run got), and whether a rule failed on the base. Each run's `no_files` why goes to the report as (rule id, why), in
/// run order, and `check` reaches the report in every mode.
/// - No `base`, or `added_lines`: `world.build_report` with `base` (repository top, base commit) as given; nothing runs
///   on the base.
/// - `base` and not `added_lines`, the comparison: the rules `base_ids` picks run on the base commit through
///   `world.run_rules_at_base` with the head's folder and paths (no run when it picks none), `base_compared` merges
///   that run into the head's outcomes, and `world.build_report_compared` builds the report with `base` and the base
///   findings. The base run counts no savings: its runs reach only the report.
pub(crate) fn check_report(
    world: &CheckWorld,
    rules: &RuleFile,
    head: (&Path, &[RelPath]),
    base: Option<(&Path, &Oid)>,
    added_lines: bool,
    runs: Vec<RuleRun>,
    check: &ApprovalCheck,
) -> Result<(Report, bool), ReportError> {
    let no_files = runs.iter().filter_map(|r| Some((r.rule.clone(), r.no_files.clone()?))).collect();
    let (top, oid) = match base {
        Some(at) if !added_lines => at,
        _ => {
            let outcomes = runs.into_iter().map(|run| (run.rule, run.outcome)).collect();
            return (world.build_report)(rules, outcomes, base, no_files, check).map(|report| (report, false));
        }
    };
    let ids = base_ids(rules, &runs);
    let base_runs =
        if ids.is_empty() { Vec::new() } else { (world.run_rules_at_base)(rules, head.0, head.1, oid.as_str(), &ids).runs };
    let outcomes = runs.into_iter().map(|run| (run.rule, run.outcome)).collect();
    let (outcomes, base_findings, failed) = base_compared(outcomes, base_runs, oid);
    (world.build_report_compared)(rules, outcomes, (top, oid), base_findings, no_files, check).map(|report| (report, failed))
}
