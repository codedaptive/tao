// codechi:test zut
use super::actionlint_answered;

#[test]
fn actionlint_answered_counts_records() {
    let pair = r#"{"errors":[{"kind":"foo"},  {"kind": "bar"} ],"kinds":[]}"#;
    for (label, stdout, checks, expected) in [
        ("none", pair, &["other"][..], 0),
        ("raw error", pair, &["bar"], 15),
        ("two checks", pair, &["foo", "bar"], 29),
        ("unreadable", "not JSON", &["foo"], 0),
        ("unicode", r#"{"errors":[{"kind":"é"}]}"#, &["é"], 12),
        (
            "counted then unreadable",
            r#"{"errors":[{"kind":"foo"},{"kind":1},{"kind":"foo"}]}"#,
            &["foo"],
            14,
        ),
    ] {
        assert_eq!(actionlint_answered(stdout, checks), expected, "{label}");
    }
}
