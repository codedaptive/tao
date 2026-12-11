use super::periphery_unanswered;

#[test]
fn periphery_unanswered_counts_records() {
    let pair = r#"[{"hints":["x","unused"]}, {"hints":["other"]} ]"#;
    for (label, stdout, checks, expected) in [
        ("all", include_str!("fixtures/scan.json"), &["all"][..], 0),
        ("one result", pair, &["unused"], 19),
        ("two checks", pair, &["unused", "other"], 0),
        ("unreadable", "not JSON", &["unused"], 0),
        ("unicode", r#"[{"hints":["é"]}]"#, &["unused"], 15),
    ] {
        assert_eq!(periphery_unanswered(stdout, checks), expected, "{label}");
    }
}
