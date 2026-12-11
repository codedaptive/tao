//! `NewRuffRule`: a ruff rule an import adds to the rule file for one of the project's selectors.
//! Covered by plan_import_rules_tests.rs (the plans it returns) and import_rule_text_tests.rs.

use std::collections::BTreeMap;

/// One rule `cctao import ruff` writes: id `ruff-<selector in lower case>`, check the selector, and the project's
/// silencer entries that overlap the selector (`plan_import_rules`'s `covers`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NewRuffRule {
    pub(crate) id: String,
    pub(crate) check: String,
    /// Its `params.ignore`; empty writes none.
    pub(crate) ignore: Vec<String>,
    /// Its `params.per_file_ignores`, glob to codes; empty writes none.
    pub(crate) per_file_ignores: BTreeMap<String, Vec<String>>,
    /// Its `config`: the file holding the project's other ruff settings, when there are any.
    pub(crate) config: Option<String>,
}
