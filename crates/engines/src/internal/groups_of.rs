//! `groups_of`: the rules of a rule file split into the groups `run_rules_listed` runs them in.

use crate::clippy::clippy_conf_free;
use crate::host::Host;
use crate::runs_apart::runs_apart;
use crate::sets_dir_threshold::sets_dir_threshold;
use crate::shared_groups::shared_groups;
use crate::types::Stop;
use rules::Rule;
use std::path::Path;

/// The shared groups of `rules` (`shared_groups`). A rule that `runs_apart` is always alone: it runs over the folder
/// while the rest of its engine's rules run on the paths given. A rule that `sets_dir_threshold` is alone too unless
/// `clippy_conf_free` holds for `folder`, asked through `host` only when such a rule is in a group of more than one.
pub(crate) fn groups_of(rules: &[Rule], folder: Result<&Path, &Stop>, host: &Host) -> Vec<Vec<usize>> {
    let groups = shared_groups(rules, &runs_apart);
    let shared = |group: &Vec<usize>| group.len() > 1 && group.iter().any(|at| sets_dir_threshold(&rules[*at]));
    if !groups.iter().any(shared) || folder.ok().is_some_and(|folder| clippy_conf_free(folder, host)) {
        return groups;
    }
    shared_groups(rules, &|rule| runs_apart(rule) || sets_dir_threshold(rule))
}
