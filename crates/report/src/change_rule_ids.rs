//! `change_rule_ids`: the ids of the ast-grep rules that judge a change against its base themselves.

use rules::{Engine, RuleFile};

/// The id of every rule of `rules` (`RuleFile::rules_in_order`) that runs ast-grep in its count mode (param
/// `count = "setup-vs-tests"`), in that order. Such a rule compares the change with the base itself, so the comparison
/// keeps its findings as they come. A finding of the `git` engine is the other change finding; its engine tells it.
pub(crate) fn change_rule_ids(rules: &RuleFile) -> Vec<&str> {
    rules
        .rules_in_order()
        .into_iter()
        .filter(|rule| {
            rule.engine == Engine::AstGrep
                && rule.params.get("count").and_then(|value| value.as_str()) == Some("setup-vs-tests")
        })
        .map(|rule| rule.id.as_str())
        .collect()
}
