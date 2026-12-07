//! `narrows`: whether a rule's run is narrowed to the paths a check is given.

use crate::entry::Narrow;
use crate::entry_of::entry_of;
use crate::gitleaks::settings_held;
use crate::runs_apart::runs_apart;
use crate::types::Stop;
use rules::{Engine, RelPath, Rule};
use std::path::Path;

/// True when `rule`'s engine narrows (its entry's `narrow` is not `Narrow::Cannot`), its check is not one that
/// `runs_apart`, it is not an ast-grep rule in count mode (a `count` param), and it is not a gitleaks rule one of whose
/// paths `given` (relative to `folder`, the rule file's folder) `settings_held` says holds gitleaks settings of its
/// own. Count mode judges the change as a whole, as the git entry does, so it cannot be narrowed; gitleaks
/// given such a path would read settings the run over the folder never reads, so `run_gitleaks` runs over the folder.
/// A rule that narrows runs on the paths given, and its checked files are those `checked_files` cuts to them; any
/// other runs over the folder. With `folder` unresolved no path is looked at.
pub(crate) fn narrows(rule: &Rule, folder: Result<&Path, &Stop>, given: &[RelPath]) -> bool {
    let count_mode = rule.engine == Engine::AstGrep && rule.params.contains_key("count");
    let own_settings = rule.engine == Engine::Gitleaks && folder.is_ok_and(|folder| settings_held(folder, given));
    entry_of(rule.engine).narrow != Narrow::Cannot && !runs_apart(rule) && !count_mode && !own_settings
}
