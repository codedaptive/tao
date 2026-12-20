// codechi:test zut
use super::stylelint_counted;

#[test]
fn stylelint_counted_records() {
    let one = r#"[{"warnings":[{"rule":"a"}]}]"#;
    let pair = r#"Node warning
[{"warnings":[{"rule":"a"}, {"rule": "é"} ]}]"#;
    for (label, stderr, checks, expected) in [
        ("warning", one, &["a"][..], 12),
        ("node only", pair, &["x"], 13),
        ("unicode", pair, &["é"], 26),
        ("both", pair, &["a", "é"], 38),
        ("no report", "bad", &["a"], 3),
        ("outside", " \t[] \r\n", &["a"], 5),
        ("unreadable", "[bad", &["a"], 0),
        ("counted then unreadable", "note\n[{\"warnings\":[{\"rule\":\"a\"},{\"rule\":5},{\"rule\":\"a\"}]}]", &["a"], 17),
    ] {
        assert_eq!(stylelint_counted(stderr, checks), expected, "{label}");
    }
}
