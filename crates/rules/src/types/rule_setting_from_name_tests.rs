// codechi:test zut

use super::RuleSetting;

#[test]
fn rule_setting_from_name_reads_only_listed_names() {
    for (name, setting) in [
        ("ast_grep_rule_hard_linked", Some(RuleSetting::AstGrepRuleHardLinked)),
        ("ast_grep_rule_outside_folder", Some(RuleSetting::AstGrepRuleOutsideFolder)),
        ("ast_grep_rule_through_links", Some(RuleSetting::AstGrepRuleThroughLinks)),
        ("nope", None),
        ("Ast_Grep_Rule_Hard_Linked", None),
    ] {
        assert_eq!(RuleSetting::from_name(name), setting, "{name:?}");
    }
}
