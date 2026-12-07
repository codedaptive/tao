//! `run_in_copy`: a rule file's rules run in a base copy, the head's environment brought in. It runs engines and git
//! and writes the real filesystem, so it has no unit-test sibling: its proof is the zone integration tests in
//! tests/base_run.rs.

use crate::absent_at_base::absent_at_base;
use crate::link_head_entries::link_head_entries;
use crate::run_rules_versioned_at::run_rules_versioned_at;
use crate::stopped::stopped;
use crate::types::CheckedRules;
use crate::unrun::unrun;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

/// The rules of `picked` run in `copy`, the base's working copy. When the copy has no folder at `rel`, the rule
/// file's folder relative to the repository's top, there is nothing to check there (`absent_at_base`) and nothing is
/// linked. Otherwise the head's entries are brought in first (`link_head_entries`, from the head's top `top`: linked,
/// each link pushed onto `links`, or copied, or for a compile database written with its paths moved), and a stop
/// there makes every rule that outcome (`stopped`); then the rules run as `run_rules_versioned_at` runs them,
/// with the rule file's folder at `rel` in the copy, `only` as given and `revision`, the base's commit id, as the
/// run's base. The id is passed rather than the user's name for the base,
/// since the copy does not hold the head's branch names.
pub(crate) fn run_in_copy(
    picked: &RuleFile,
    copy: &Path,
    rel: &Path,
    only: &[RelPath],
    revision: &str,
    top: &Path,
    links: &mut Vec<PathBuf>,
) -> CheckedRules {
    let folder = copy.join(rel);
    if !folder.is_dir() {
        return absent_at_base(picked);
    }
    if let Err(stop) = link_head_entries(top, copy, links) {
        return unrun(picked, &|rule| stopped(rule, stop.clone(), &[]));
    }
    let mut at_base = picked.clone();
    at_base.folder = folder;
    run_rules_versioned_at(&at_base, copy, only, Some(revision))
}
