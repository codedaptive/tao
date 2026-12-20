// codechi:test zut
use super::ruff_answered;

#[test]
fn ruff_answered_counts_records() {
    let pair = r#"[{"code":"F401"}, {"code": "E711"} ]"#;
    for (label, stdout, checks, expected) in [
        ("none", pair, &["B"][..], 0),
        ("raw diagnostic", pair, &["E"], 16),
        ("two checks", pair, &["E7", "F4"], 31),
        ("unreadable", "not JSON", &["F"], 0),
        ("unicode", r#"[{"code":"é"}]"#, &["ALL"], 12),
        ("no code", r#"[{"code":null}]"#, &["ALL"], 0),
        (
            "counted then unreadable",
            r#"[{"code":"F401"},{"code":1},{"code":"F401"}]"#,
            &["F401"],
            15,
        ),
    ] {
        assert_eq!(ruff_answered(stdout, checks), expected, "{label}");
    }
}
