// codechi:test zut
use super::ruff_answered;

#[test]
fn ruff_answered_counts_records() {
    let pair = r#"[{"code":"F401"}, {"code": "E711"} ]"#;
    let mut failed = Vec::new();
    for (label, stdout, checks, expected) in [
        ("none", pair, &["B"][..], 0),
        ("raw diagnostic", pair, &["E"], 16),
        ("overlapping checks", pair, &["E", "E7"], 16),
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
        let row = std::panic::catch_unwind(|| {
            assert_eq!(ruff_answered(stdout, checks), expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
