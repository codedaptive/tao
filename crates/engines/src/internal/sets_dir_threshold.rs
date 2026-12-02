//! `sets_dir_threshold`: whether a rule sets a threshold that reaches its engine through a temporary folder.

use crate::entry::{Params, Reach};
use crate::entry_of::entry_of;
use rules::Rule;

/// True when the rule's engine takes thresholds by `Reach::Dir` (clippy's `max_nesting`, written as `clippy.toml` in
/// the folder named by `CLIPPY_CONF_DIR`) and the rule's `params` name one of them.
pub(crate) fn sets_dir_threshold(rule: &Rule) -> bool {
    match entry_of(rule.engine).params {
        Params::Thresholds { thresholds, reach: Reach::Dir { .. }, .. } => {
            thresholds.iter().any(|threshold| rule.params.contains_key(threshold.name))
        }
        _ => false,
    }
}
