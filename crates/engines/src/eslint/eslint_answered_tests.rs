// codechi:test zut
use super::eslint_answered;

#[test]
fn eslint_answered_records() {
    let one = r#"[{"messages":[{"ruleId":"a"}]}]"#;
    let pair = r#"[{"messages":[{"ruleId":"a"}],"suppressedMessages":[ {"ruleId": "é"} ]}]"#;
    for (label, stdout, checks, expected) in [
        ("message", one, &["a"][..], 14),
        ("suppressed unicode", pair, &["é"], 15),
        ("both", pair, &["a", "é"], 29),
        ("missing and null IDs", r#"[{"messages":[{},{"ruleId":null},{"ruleId":"a"}]}]"#, &["a"], 14),
        ("no match", pair, &["other"], 0),
        ("unreadable", "bad", &["a"], 0),
        (
            "counted then unreadable",
            r#"[{"messages":[{"ruleId":"a"},{"ruleId":1},{"ruleId":"a"}]}]"#,
            &["a"],
            14,
        ),
    ] {
        assert_eq!(eslint_answered(stdout, checks), expected, "{label}");
    }
}
