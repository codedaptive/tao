use super::sarif_unanswered;

#[test]
fn sarif_unanswered_records() {
    let pair = r#"{"runs":[{"results":[{"ruleId":"a"}]},{"results":[ {"rule":{"id":"é"}} ]}]}"#;
    let missing = r#"{"runs":[{"results":[{}]}]}"#;
    for (label, stdout, checks, expected) in [
        ("all ids", pair, &["ALL"][..], 0),
        ("one omitted", pair, &["é"], 14),
        ("either", pair, &["a", "b,é"], 0),
        ("unreadable", "bad", &["a"], 0),
        ("unicode fallback", pair, &["a"], 19),
        ("missing id", missing, &["ALL"], 2),
    ] {
        assert_eq!(sarif_unanswered(stdout, checks), expected, "{label}");
    }
}
