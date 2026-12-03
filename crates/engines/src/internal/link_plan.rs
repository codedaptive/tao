//! `link_plan`: the head's entries to link into a base copy.

use crate::covers::covers;
use rules::RelPath;

/// The entries of the head to link into the base copy, in taking order: every `ignored` entry (ccvcslib's
/// `ignored_folders`, where a wholly ignored folder ends in `/`), then every `nested` entry (the path of a nested repository, from ccvcslib's `nested_repository_pins`).
/// Each loses one trailing `/`, and one left empty is skipped. An entry is skipped when `holds` says the copy already
/// holds something at its path, or when it equals or lies under an entry already planned (by whole path parts:
/// `sub/y.log` lies under `sub`, `subx` does not). Only planned entries shadow: one under a held entry is kept.
pub(crate) fn link_plan(ignored: &[String], nested: &[String], holds: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut plan: Vec<String> = Vec::new();
    for entry in ignored.iter().chain(nested) {
        let entry = entry.strip_suffix('/').unwrap_or(entry);
        let path = RelPath::new(entry);
        if entry.is_empty() || holds(entry) || plan.iter().any(|planned| covers(&RelPath::new(planned), &path)) {
            continue;
        }
        plan.push(entry.to_string());
    }
    plan
}
