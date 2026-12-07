//! `gitleaks_sources`: the paths a narrowed gitleaks rule scans, one `gitleaks dir` run each.

use crate::covers::covers;
use rules::RelPath;

/// The entries of `only` (relative to the rule file's folder) gitleaks is given, one run each, in their order: an
/// entry under another entry, or equal to an earlier one, is left out, since its run would report the same secrets
/// twice.
pub(crate) fn gitleaks_sources(only: &[RelPath]) -> Vec<RelPath> {
    let inside = |at: usize, entry: &RelPath| {
        let wider = |(other, wide): (usize, &RelPath)| other != at && covers(wide, entry) && (wide != entry || other < at);
        only.iter().enumerate().any(wider)
    };
    only.iter().enumerate().filter(|(at, entry)| !inside(*at, entry)).map(|(_, entry)| entry.clone()).collect()
}
