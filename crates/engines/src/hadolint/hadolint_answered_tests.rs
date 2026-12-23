// codechi:test zut
use super::hadolint_answered;

#[test]
fn hadolint_answered_records() {
    let log = r#"{"runs":[{"results":[{"ruleId":"DL1000"},{"ruleId":"DL3000"}]}]}"#;
    for (label, stdout, checks, expected) in [
        ("failure and check", log, &["DL3000"][..], 38),
        ("failure only", log, &["DL3001"], 19),
        ("no checks", log, &[], 0),
        (
            "counted then unreadable",
            r#"{"runs":[{"results":[{"ruleId":"DL3000"},{"ruleId":1},{"ruleId":"DL3000"}]}]}"#,
            &["DL3000"],
            19,
        ),
    ] {
        assert_eq!(hadolint_answered(stdout, checks), expected, "{label}");
    }
}
