// codechi:test zut
use super::sarif_answered;

#[test]
fn sarif_answered_records() {
    let pair = r#"{"runs":[{"results":[{"ruleId":"a"}]},{"results":[ {"rule":{"id":"é"}} ]}]}"#;
    let missing = r#"{"runs":[{"results":[{}]}]}"#;
    for (label, stdout, checks, expected) in [
        ("all", pair, &["ALL"][..], 33),
        ("ruleId", pair, &["a"], 14),
        ("fallback", pair, &["é"], 19),
        ("both", pair, &["a", "b,é"], 33),
        ("missing id", missing, &["ALL"], 0),
        ("no match", pair, &["other"], 0),
        ("unreadable", "bad", &["ALL"], 0),
        (
            "counted then unreadable",
            r#"{"runs":[{"results":[{"ruleId":"a"},{"ruleId":1},{"ruleId":"a"}]}]}"#,
            &["a"],
            14,
        ),
    ] {
        assert_eq!(sarif_answered(stdout, checks), expected, "{label}");
    }
}
