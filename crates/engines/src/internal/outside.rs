use rules::RuleSetting;

pub(crate) fn outside(check: &str) -> String {
    format!("ast-grep rule {check} is outside the rule file's folder (override: {})", RuleSetting::AstGrepRuleOutsideFolder.name())
}
