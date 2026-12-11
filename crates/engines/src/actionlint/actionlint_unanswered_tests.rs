use super::actionlint_unanswered;

#[test]
fn actionlint_unanswered_counts_records() {
    let pair = r#"{"errors":[{"kind":"foo"},  {"kind": "bar"} ],"kinds":[]}"#;
    for (label, stdout, checks, expected) in [
        ("all", include_str!("fixtures/shellcheck.json"), &["shellcheck"][..], 0),
        ("raw error", pair, &["foo"], 15),
        ("two checks", pair, &["foo", "bar"], 0),
        ("unreadable", "not JSON", &["foo"], 0),
        ("unicode", r#"{"errors":[{"kind":"é"}]}"#, &["foo"], 12),
    ] {
        assert_eq!(actionlint_unanswered(stdout, checks), expected, "{label}");
    }
}
