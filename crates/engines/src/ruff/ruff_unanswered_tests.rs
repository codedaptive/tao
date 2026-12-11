use super::ruff_unanswered;

#[test]
fn ruff_unanswered_counts_records() {
    let pair = include_str!("fixtures/e711_and_f401.json");
    for (label, stdout, checks, expected) in [
        ("all", pair, &["ALL"][..], 0),
        ("raw diagnostic", r#"[{"code":"F401"}, {"code": "E711"} ]"#, &["F"], 16),
        ("two checks", pair, &["E7", "F4"], 0),
        ("unreadable", "not JSON", &["F"], 0),
        ("unicode", r#"[{"code":"é"}]"#, &["F"], 12),
        ("no code", r#"[{"code":null}]"#, &["ALL"], 13),
    ] {
        assert_eq!(ruff_unanswered(stdout, checks), expected, "{label}");
    }
}
