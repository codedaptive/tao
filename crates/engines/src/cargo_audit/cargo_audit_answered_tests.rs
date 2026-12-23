// codechi:test zut
use super::cargo_audit_answered;

#[test]
fn cargo_audit_answered_records() {
    let pair = r#"{"vulnerabilities":{"list":[{"advisory":{"id":"a"}}]},
        "warnings":{"notice":[ {"advisory":{"id":"é"}} ]}}"#;
    let yanked = r#"{"vulnerabilities":{"list":[]},"warnings":{"yanked":[{"advisory":null}]}}"#;
    for (label, stdout, checks, expected) in [
        ("all", pair, &["all"][..], 46),
        ("kind", pair, &["notice"], 23),
        ("id", pair, &["é"], 23),
        ("kind and id", pair, &["vulnerability", "é"], 46),
        ("overlap", pair, &["notice", "é"], 23),
        ("no advisory", yanked, &["all"], 0),
        ("no match", pair, &["other"], 0),
        ("unreadable", "bad", &["all"], 0),
        (
            "counted then unreadable",
            r#"{"vulnerabilities":{"list":[{"advisory":{"id":"a"}}]},
                "warnings":{"notice":[{"advisory":{"id":1}}],"unmaintained":[{"advisory":{"id":"b"}}]}}"#,
            &["all"],
            23,
        ),
    ] {
        assert_eq!(cargo_audit_answered(stdout, checks), expected, "{label}");
    }
}
