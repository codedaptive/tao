// codechi:test zut
use super::periphery_answered;

#[test]
fn periphery_answered_counts_records() {
    let pair = r#"[{"hints":["x","unused"]}, {"hints":["other"]} ]"#;
    for (label, stdout, checks, expected) in [
        ("none", pair, &["missing"][..], 0),
        ("all", pair, &["all"], 43),
        ("one result", pair, &["unused", "x"], 24),
        ("two checks", pair, &["unused", "other"], 43),
        ("unreadable", "not JSON", &["unused"], 0),
        ("unicode", r#"[{"hints":["é"]}]"#, &["é"], 15),
        (
            "counted then unreadable",
            r#"[{"hints":["unused"]},{"hints":1},{"hints":["unused"]}]"#,
            &["unused"],
            20,
        ),
    ] {
        assert_eq!(periphery_answered(stdout, checks), expected, "{label}");
    }
}
