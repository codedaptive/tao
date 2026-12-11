use super::shellcheck_unanswered;

#[test]
fn shellcheck_unanswered_counts_records() {
    let pair = include_str!("fixtures/sc2086.json");
    for (label, stdout, checks, expected) in [
        ("all", r#"{"comments":[{"code":2086}]}"#, &["SC2086"][..], 0),
        ("raw comment", r#"{"comments":[ {"code": 2250} ]}"#, &["SC2086"], 14),
        ("two checks", pair, &["SC2086", "SC2250"], 0),
        ("unreadable", "not JSON", &["SC2086"], 0),
        ("unicode", r#"{"comments":[{"code":1,"m":"é"}]}"#, &["SC2086"], 18),
    ] {
        assert_eq!(shellcheck_unanswered(stdout, checks), expected, "{label}");
    }
}
