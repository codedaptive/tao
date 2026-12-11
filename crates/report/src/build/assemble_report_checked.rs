//! `assemble_report_checked`: the report from the rules' outcomes, given the new-only filter and cli's approval
//! check.

use super::{expired_entry, stderr_tail, watch_ids, ListLengths, ReportDay};
use crate::exceptions::{silenced_by_rule, unverified_of};
use crate::record::rules_record;
use crate::{
    out_of_play, split_by_exceptions, ApprovalCheck, ApprovalsReport, Counts, Expired, Failed, NotAvailable, Oid,
    Report, RuleState, Silenced,
};
use rules::{Finding, RuleFile, RuleOutcome};

pub(crate) fn assemble_report_checked(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: Option<Oid>,
    today: ReportDay,
    no_files: &[(String, String)],
    keep_new: impl FnOnce(Vec<Finding>) -> Vec<Finding>,
    check: &ApprovalCheck,
) -> Report {
    let (mut covers_nothing, mut not_applicable, dropped_ids) = out_of_play(rules, base.is_none(), no_files);
    let dropped = |rule: &str| dropped_ids.contains(&rule);
    let mut findings = Vec::new();
    let mut not_available = Vec::new();
    let mut failed = Vec::new();
    let mut states: Vec<(String, RuleState, Option<String>)> = Vec::new();
    for (name, outcome) in outcomes {
        match outcome {
            RuleOutcome::Findings(found) => {
                states.push((name, RuleState::Ran, None));
                states.extend(found.iter().map(|f| (f.rule.clone(), RuleState::Ran, None)));
                findings.extend(found.into_iter().filter(|f| !dropped(&f.rule)));
            }
            RuleOutcome::NotAvailable { rule, .. } | RuleOutcome::Failed { rule, .. } if dropped(&rule) => {}
            RuleOutcome::NotAvailable { rule, engine, why } => {
                states.push((rule.clone(), RuleState::NotAvailable, Some(why.clone())));
                not_available.push(NotAvailable { rule, engine, why });
            }
            RuleOutcome::Failed { rule, engine, code, stderr } => {
                states.push((rule.clone(), RuleState::Failed, None));
                failed.push(Failed { rule, engine, code, stderr_tail: stderr_tail(&stderr) });
            }
        }
    }
    let silencing = {
        let mut file = rules.clone();
        file.exceptions.retain(|e| !check.unverified.iter().any(|(u, _)| u == e));
        file
    };
    let (mut kept, silenced) = split_by_exceptions(&silencing, keep_new(findings), today.day);
    let unverified = unverified_of(rules, check);
    let expired: Vec<Expired> = rules.exceptions_expired(today.day).into_iter().filter_map(expired_entry).collect();
    let mut silenced: Vec<Silenced> =
        silenced.into_iter().map(|(finding, exception)| Silenced { finding, exception }).collect();
    kept.sort_by(|a, b| place(a).cmp(&place(b)));
    silenced.sort_by(|a, b| place(&a.finding).cmp(&place(&b.finding)));
    not_available.sort_by(|a, b| a.rule.cmp(&b.rule));
    failed.sort_by(|a, b| a.rule.cmp(&b.rule));
    let record = rules_record(rules, &states, (&covers_nothing, &not_applicable), no_files, &kept, &silenced);
    let watch = watch_ids(rules);
    let counted = |rule: &str| !watch.contains(&rule);
    kept.retain(|finding| counted(&finding.rule));
    silenced.retain(|entry| counted(&entry.finding.rule));
    not_available.retain(|entry| counted(&entry.rule));
    failed.retain(|entry| counted(&entry.rule));
    covers_nothing.retain(|entry| counted(&entry.rule));
    not_applicable.retain(|entry| counted(&entry.rule));
    Report {
        counts: Counts::of(
            &kept,
            ListLengths {
                silenced: silenced.len(),
                not_available: not_available.len(),
                failed: failed.len(),
                not_applicable: not_applicable.len(),
                covers_nothing: covers_nothing.len(),
                expired: expired.len(),
                unverified: unverified.len(),
            },
        ),
        silenced_by_rule: silenced_by_rule(rules, &silenced, &[]),
        date: today.date,
        engines: Vec::new(),
        settings_silenced: Vec::new(),
        findings: kept,
        silenced,
        exceptions_in_force: rules.exceptions.len() - expired.len(),
        not_available,
        failed,
        skipped: Vec::new(),
        base,
        base_mode: None,
        covers_nothing,
        not_applicable,
        expired,
        unverified,
        approvals: ApprovalsReport { by: check.by, checked: check.checked },
        record,
    }
}

/// The report's order key for a finding. `Option`'s order puts a finding with no line or col before any with one.
fn place(finding: &Finding) -> (&str, Option<u32>, Option<u32>, &str) {
    (finding.path.as_str(), finding.line(), finding.col, &finding.rule)
}
