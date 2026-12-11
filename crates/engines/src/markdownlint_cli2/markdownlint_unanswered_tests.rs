use super::markdownlint_unanswered;

#[test]
fn markdownlint_unanswered_counts_records() {
    let pair = r#"[{"ruleNames":["MD041","first"]}, {"ruleNames":["MD013"]} ]"#;
    for (label, stdout, checks, expected) in [
        ("alias", include_str!("fixtures/notes.json"), &["FIRST-LINE-H1"][..], 0),
        ("one result", pair, &["FIRST"], 23),
        ("two checks", pair, &["first", "md013"], 0),
        ("unreadable", "not JSON", &["MD041"], 0),
        ("unicode", r#"[{"ruleNames":["é"]}]"#, &["MD041"], 19),
    ] {
        assert_eq!(markdownlint_unanswered(stdout, checks), expected, "{label}");
    }
}
