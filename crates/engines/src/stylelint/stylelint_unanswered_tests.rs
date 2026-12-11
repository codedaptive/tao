use super::stylelint_unanswered;

#[test]
fn stylelint_unanswered_records() {
    let one = r#"[{"warnings":[{"rule":"a"}]}]"#;
    let pair = r#"Node warning
[{"warnings":[{"rule":"a"}, {"rule": "é"} ]}]"#;
    for (label, stdout, checks, expected) in [
        ("all answer", one, &["a"][..], 0),
        ("one omitted", pair, &["é"], 12),
        ("either", pair, &["a", "é"], 0),
        ("unreadable", "bad", &["a"], 0),
        ("unicode and inner space", pair, &["a"], 13),
    ] {
        assert_eq!(stylelint_unanswered(stdout, checks), expected, "{label}");
    }
}
