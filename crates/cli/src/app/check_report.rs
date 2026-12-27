use super::base_compared::base_compared;
use super::base_ids::base_ids;
use super::CheckWorld;
use engines::RuleRun;
use report::{ApprovalCheck, Oid, Report, ReportError};
use rules::{RelPath, RuleFile};
use std::io::Write;
use std::path::Path;

pub(crate) fn check_report(
    world: &CheckWorld,
    rules: &RuleFile,
    head: (&Path, &[RelPath]),
    base: Option<(&Path, &Oid)>,
    added_lines: bool,
    mut runs: Vec<RuleRun>,
    check: &ApprovalCheck,
    err: &mut dyn Write,
) -> Result<(Report, bool), ReportError> {
    let no_files = runs.iter().filter_map(|r| Some((r.rule.clone(), r.no_files.clone()?))).collect();
    let skipped = runs
        .iter_mut()
        .flat_map(|run| run.skipped.drain(..))
        .map(|entry| report::Skipped { rule: entry.rule, engine: entry.engine, path: entry.path, why: entry.why })
        .collect();
    let uncertain = runs
        .iter_mut()
        .flat_map(|run| run.uncertain.drain(..))
        .map(|entry| report::Uncertain { rule: entry.rule, engine: entry.engine, path: entry.path, why: entry.why })
        .collect();
    let (top, oid) = match base {
        Some(at) if !added_lines => at,
        _ => {
            let outcomes = runs.into_iter().map(|run| (run.rule, run.outcome)).collect();
            return (world.build_report)(rules, outcomes, base, no_files, check)
                .map(|report| (report.with_skipped(skipped).with_uncertain(uncertain), false));
        }
    };
    let ids = base_ids(rules, &runs);
    let base_runs =
        if ids.is_empty() { Vec::new() } else { (world.run_rules_at_base)(rules, head.0, head.1, oid.as_str(), &ids, err).runs };
    let outcomes = runs.into_iter().map(|run| (run.rule, run.outcome)).collect();
    let (outcomes, base_findings, failed) = base_compared(outcomes, base_runs, oid);
    (world.build_report_compared)(rules, outcomes, (top, oid), base_findings, no_files, check)
        .map(|report| (report.with_skipped(skipped).with_uncertain(uncertain), failed))
}
