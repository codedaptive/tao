// codechi:test zut
use super::markdownlint_answered;

#[test]
fn markdownlint_answered_counts_records() {
    let pair = r#"[{"ruleNames":["MD041","first"]}, {"ruleNames":["MD013"]} ]"#;
    for (label, stdout, checks, expected) in [
        ("none", pair, &["MD999"][..], 0),
        ("alias once", pair, &["FIRST", "md041"], 31),
        ("two checks", pair, &["first", "md013"], 54),
        ("unreadable", "not JSON", &["MD041"], 0),
        ("unicode", r#"[{"ruleNames":["é"]}]"#, &["é"], 19),
        (
            "counted then unreadable",
            r#"[{"ruleNames":["MD041"]},{"ruleNames":1},{"ruleNames":["MD041"]}]"#,
            &["MD041"],
            23,
        ),
    ] {
        assert_eq!(markdownlint_answered(stdout, checks), expected, "{label}");
    }
}
