use super::fixture_rules::fixture_rules;

#[test]
fn fixture_rules_keep_one_house_rule_and_the_three_engine_rules() {
    let file = rules::RuleFile::parse(&fixture_rules(), std::path::Path::new("."))
        .expect("invalid performance fixture rules");
    assert_eq!(
        file.rules.iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(),
        ["tm-house-test-ratio", "no-unwrap", "no-none-compare", "no-force-cast"]
    );
    assert!(file.not_applicable_rules.is_empty());
    assert_eq!(file.baseline, ["house@2"]);
}
