//! `RuleGain`: the params and `config` an import adds to a ruff rule the rule file already has.
//! Covered by plan_import_rules_tests.rs (the plans it returns) and import_rule_text_tests.rs.

use std::collections::BTreeMap;

/// The silencer entries, and the `config` line, an existing ruff rule gains because its check equals one of the
/// project's selectors. The rule keeps its own id, severity and fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuleGain {
    pub(crate) id: String,
    /// True for a baseline set's rule (its id starts `tm-`): the params go into its `[[override]]`.
    pub(crate) from_set: bool,
    pub(crate) ignore: Vec<String>,
    /// Glob to codes.
    pub(crate) per_file_ignores: BTreeMap<String, Vec<String>>,
    /// The `config` the rule gains: the file holding the project's other ruff settings, for an own rule with no
    /// `config` of its own. None for a baseline set's rule, since an `[[override]]` takes no `config`.
    pub(crate) config: Option<String>,
}
