// codechi:test zut
use super::shellcheck_answered;

#[test]
fn shellcheck_answered_counts_records() {
    let pair = r#"{"comments":[{"code":2086}, {"code": 2250} ]}"#;
    for (label, stdout, checks, expected) in [
        ("none", pair, &["SC1000"][..], 0),
        ("raw comment", pair, &["SC2250"], 14),
        ("two checks", pair, &["SC2086", "SC2250"], 27),
        ("unreadable", "not JSON", &["SC2086"], 0),
        ("unicode", r#"{"comments":[{"code":1,"m":"é"}]}"#, &["SC1"], 18),
        ("no checks for parser error", r#"{"comments":[{"code":1072,"level":"error"}]}"#, &[], 0),
        ("skip", r#"{"comments":[{"code":1072,"level":"error"}]}"#, &["SC2086"], 29),
        (
            "counted then unreadable",
            r#"{"comments":[{"code":2086},{"code":null},{"code":2086}]}"#,
            &["SC2086"],
            13,
        ),
    ] {
        assert_eq!(shellcheck_answered(stdout, checks), expected, "{label}");
    }
}
