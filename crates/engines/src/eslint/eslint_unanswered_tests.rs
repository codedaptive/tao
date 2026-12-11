use super::eslint_unanswered;

#[test]
fn eslint_unanswered_records() {
    let one = r#"[{"messages":[{"ruleId":"a"}]}]"#;
    let pair = r#"[{"messages":[{"ruleId":"a"}],"suppressedMessages":[ {"ruleId": "é"} ]}]"#;
    for (label, stdout, checks, expected) in [
        ("all answer", one, &["a"][..], 0),
        ("one omitted", pair, &["é"], 14),
        ("either", pair, &["a", "é"], 0),
        ("unreadable", "bad", &["a"], 0),
        ("unicode and inner space", pair, &["a"], 15),
    ] {
        assert_eq!(eslint_unanswered(stdout, checks), expected, "{label}");
    }
}
