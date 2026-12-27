use super::RuleSetting;

impl RuleSetting {
    pub const ALL: [Self; 3] = [
        Self::AstGrepRuleHardLinked,
        Self::AstGrepRuleOutsideFolder,
        Self::AstGrepRuleThroughLinks,
    ];
}
