// codechi:test zut

use super::RuleSetting;

#[test]
fn rule_setting_name_gives_each_spelling() {
    const ROWS: [(RuleSetting, &str, &str); 3] = [
        (RuleSetting::AstGrepRuleHardLinked, RuleSetting::AstGrepRuleHardLinked.name(), "ast_grep_rule_hard_linked"),
        (
            RuleSetting::AstGrepRuleOutsideFolder,
            RuleSetting::AstGrepRuleOutsideFolder.name(),
            "ast_grep_rule_outside_folder",
        ),
        (RuleSetting::AstGrepRuleThroughLinks, RuleSetting::AstGrepRuleThroughLinks.name(), "ast_grep_rule_through_links"),
    ];
    for (setting, const_name, name) in ROWS {
        assert_eq!(const_name, name, "{setting:?}");
    }
}
