//! `watch_ids`: the ids of the rule file's watch rules.

use rules::{RuleFile, Severity};

/// The ids of the rule file's watch rules (`Severity::Watch`), `not_applicable_rules` included.
pub(crate) fn watch_ids(rules: &RuleFile) -> Vec<&str> {
    rules
        .rules_in_order()
        .into_iter()
        .filter(|rule| rule.severity == Severity::Watch)
        .map(|rule| rule.id.as_str())
        .collect()
}
