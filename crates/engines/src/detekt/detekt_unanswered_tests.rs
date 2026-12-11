use super::detekt_unanswered;

#[test]
fn detekt_unanswered_records() {
    let log = r#"{"runs":[{"results":[{"ruleId":"detekt.complexity.LongMethod"},
        {"ruleId":"detekt.complexity.LargeClass"}]}]}"#;
    for (label, stdout, checks, expected) in [
        ("set", log, &["complexity"][..], 0),
        ("one name", log, &["LargeClass"], 41),
        ("both names", log, &["LongMethod", "LargeClass"], 0),
    ] {
        assert_eq!(detekt_unanswered(stdout, checks), expected, "{label}");
    }
}
