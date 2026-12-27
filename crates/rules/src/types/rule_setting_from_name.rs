use super::RuleSetting;

impl RuleSetting {
    pub fn from_name(name: &str) -> Option<RuleSetting> {
        match name {
            "ast_grep_rule_hard_linked" => Some(Self::AstGrepRuleHardLinked),
            "ast_grep_rule_outside_folder" => Some(Self::AstGrepRuleOutsideFolder),
            "ast_grep_rule_through_links" => Some(Self::AstGrepRuleThroughLinks),
            _ => None,
        }
    }
}
