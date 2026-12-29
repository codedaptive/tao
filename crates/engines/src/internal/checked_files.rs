//! `checked_files`: the files a rule's run checked, from its folder's listing, its scope and its engine's file types.

use crate::cargo_audit::CARGO_LOCK;
use crate::kept_by::kept_by;
use crate::package_cut::package_cut;
use crate::types::RuleRun;
use rules::{Engine, RelPath, Rule, RuleOutcome};
use std::path::Path;

pub(crate) fn checked_files(
    rule: &Rule,
    run: &RuleRun,
    files: Option<&[RelPath]>,
    scripts: Option<&[RelPath]>,
    only: &[RelPath],
) -> Option<Vec<RelPath>> {
    if run.no_files.is_some() || matches!(run.outcome, RuleOutcome::NotAvailable { .. }) {
        return Some(Vec::new());
    }
    let lock = [RelPath::new(CARGO_LOCK)];
    let listing: &[RelPath] = match rule.engine {
        Engine::ShellCheck => scripts?,
        Engine::CargoAudit => &lock,
        _ => files?,
    };
    let keep = kept_by(rule.engine);
    let kept: Vec<RelPath> =
        listing.iter().filter(|file| rule.applies(file) && keep(Path::new(file.as_str()))).cloned().collect();
    let mut checked = package_cut(rule.engine, listing, kept, only);
    checked.sort();
    checked.dedup();
    Some(checked)
}
