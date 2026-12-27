// codechi:test zut

use super::RuleSetting;

#[test]
fn rule_setting_all_is_in_name_order() {
    let names = RuleSetting::ALL.map(RuleSetting::name);
    assert!(names.windows(2).all(|pair| pair[0] < pair[1]), "ALL names are sorted");
    assert_eq!(
        RuleSetting::ALL,
        [
            RuleSetting::AstGrepRuleHardLinked,
            RuleSetting::AstGrepRuleOutsideFolder,
            RuleSetting::AstGrepRuleThroughLinks,
        ],
        "ALL variants"
    );
}
