use super::RuleSetting;

impl RuleSetting {
    pub const fn name(self) -> &'static str {
        match self {
            Self::AstGrepRuleHardLinked => "ast_grep_rule_hard_linked",
            Self::AstGrepRuleOutsideFolder => "ast_grep_rule_outside_folder",
            Self::AstGrepRuleThroughLinks => "ast_grep_rule_through_links",
        }
    }
}
