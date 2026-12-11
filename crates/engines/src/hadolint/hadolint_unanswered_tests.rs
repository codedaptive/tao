use super::hadolint_unanswered;

#[test]
fn hadolint_unanswered_records() {
    let log = r#"{"runs":[{"results":[{"ruleId":"DL1000"},{"ruleId":"DL3000"}]}]}"#;
    for (label, stdout, checks, expected) in [
        ("parse failure and check", log, &["DL3000"][..], 0),
        ("parse failure only", log, &["DL3001"], 19),
    ] {
        assert_eq!(hadolint_unanswered(stdout, checks), expected, "{label}");
    }
}
