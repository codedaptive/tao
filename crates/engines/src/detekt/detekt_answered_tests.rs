// codechi:test zut
use super::detekt_answered;

#[test]
fn detekt_answered_records() {
    let log = r#"{"runs":[{"results":[{"ruleId":"detekt.complexity.LongMethod"},
        {"ruleId":"detekt.complexity.LargeClass"}]}]}"#;
    for (label, stdout, checks, expected) in [
        ("set", log, &["complexity"][..], 82),
        ("unreadable log", "not SARIF", &["complexity"], 0),
        ("no checks", log, &[], 0),
        ("one name", log, &["LargeClass"], 41),
        ("both", log, &["LongMethod", "LargeClass"], 82),
        (
            "counted then unreadable",
            r#"{"runs":[{"results":[{"ruleId":"detekt.complexity.LongMethod"},
                {"ruleId":1},{"ruleId":"detekt.complexity.LargeClass"}]}]}"#,
            &["complexity"],
            41,
        ),
    ] {
        assert_eq!(detekt_answered(stdout, checks), expected, "{label}");
    }
}
