//! `ImportRules`: what an import of the project's ruff settings does to the rule file's rules.
//! Covered by plan_import_rules_tests.rs (the plans it returns) and import_rule_text_tests.rs.

use super::new_ruff_rule::NewRuffRule;
use super::rule_gain::RuleGain;

/// The rules `plan_import_rules` plans: new rules, the params and `config` existing rules gain, the silencer
/// entries no selector covers, and the ruff rules left without the written `config`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ImportRules {
    pub(crate) new_rules: Vec<NewRuffRule>,
    pub(crate) gains: Vec<RuleGain>,
    /// Each silencer entry no selector covers, as `ignore <code>` or `per-file-ignores <glob> <code>`, in order.
    pub(crate) not_carried: Vec<String>,
    /// With a `tao-ruff.toml` written, the ids, in rule-file order, of the rule file's ruff rules whose `config` will
    /// not name it: the set's (`tm-`) rules, own rules whose check is no selector, own rules with a `config` other
    /// than it. They run without the project's kept settings once its file is renamed or cut. Empty with no such file.
    pub(crate) without_config: Vec<String>,
}
