//! `change_rule_ids`: the ids of the ast-grep rules that judge a change against its base themselves.

use rules::{Engine, RuleFile, SETUP_VS_TESTS};

/// Returns the id of every rule of `rules` whose engine is ast-grep and whose param `count` is
/// [`rules::SETUP_VS_TESTS`] (count mode), in rule-file order (`RuleFile::rules_in_order`). Such a rule compares the
/// change with the base itself, so a comparison against a base keeps its findings as they come.
pub fn change_rule_ids(rules: &RuleFile) -> Vec<&str> {
    rules
        .rules_in_order()
        .into_iter()
        .filter(|rule| {
            rule.engine == Engine::AstGrep
                && rule.params.get("count").and_then(|value| value.as_str()) == Some(SETUP_VS_TESTS)
        })
        .map(|rule| rule.id.as_str())
        .collect()
}
