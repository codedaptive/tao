//! `RuleFileEdit`: the rule file's text after an import, and what the import added to it.
//! Covered by import_rule_text_tests.rs (what import_rule_text returns).

/// The edited rule file and, for a preview, each addition in order as (what, the lines added or changed), such as
/// ("rule ruff-e", "[[rule]]\n...") or ("params of ruff-x", "params.ignore = [\"E501\"]").
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuleFileEdit {
    pub(crate) text: String,
    pub(crate) added: Vec<(String, String)>,
}
