use super::cargo_audit_unanswered;

#[test]
fn cargo_audit_unanswered_records() {
    let pair = r#"{"vulnerabilities":{"list":[{"advisory":{"id":"a"}}]},
        "warnings":{"notice":[ {"advisory":{"id":"é"}} ]}}"#;
    let yanked = r#"{"vulnerabilities":{"list":[]},"warnings":{"yanked":[{"advisory":null}]}}"#;
    for (label, stdout, checks, expected) in [
        ("all", pair, &["all"][..], 0),
        ("warning kind", pair, &["notice"], 23),
        ("kind and id", pair, &["vulnerability", "é"], 0),
        ("unreadable", "bad", &["all"], 0),
        ("unicode", pair, &["a"], 23),
        ("no advisory", yanked, &["all"], 17),
    ] {
        assert_eq!(cargo_audit_unanswered(stdout, checks), expected, "{label}");
    }
}
