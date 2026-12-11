use super::dart_unanswered;

#[test]
fn dart_unanswered_counts_records() {
    let pair = "INFO|LINT|X|a|1|2|3|m\nINFO|LINT|Y|b|1|2|3|m\r\n";
    for (label, stdout, checks, expected) in [
        ("all", "INFO|LINT|X|a|1|2|3|m\n", &["x"][..], 0),
        ("whole line", pair, &["x"], 23),
        ("two checks", pair, &["x", "y"], 0),
        ("unreadable", "INFO|LINT|X|a|1|2|3|m\nbad", &["y"], 0),
        ("unicode and escape", "INFO|LINT|X|a\\|b|1|2|3|é", &["y"], 24),
    ] {
        assert_eq!(dart_unanswered(stdout, checks), expected, "{label}");
    }
}
