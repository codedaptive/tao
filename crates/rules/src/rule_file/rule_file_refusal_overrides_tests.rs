// codechi:test zut

use crate::{RuleFile, RuleSetting};

#[test]
fn rule_file_refusal_overrides_cases() {
    let cases = [
        ("new file", RuleFile::new(".".into()), Vec::<String>::new()),
        (
            "names",
            RuleFile {
                refusal_overrides: vec![RuleSetting::AstGrepRuleHardLinked, RuleSetting::AstGrepRuleThroughLinks],
                ..RuleFile::new(".".into())
            },
            vec!["ast_grep_rule_hard_linked".into(), "ast_grep_rule_through_links".into()],
        ),
    ];
    for (name, file, expected) in cases {
        assert_eq!(file.refusal_overrides(), expected, "{name}");
    }
}
