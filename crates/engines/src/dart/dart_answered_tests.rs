// codechi:test zut
use super::dart_answered;

#[test]
fn dart_answered_counts_records() {
    let pair = "INFO|LINT|X|a|1|2|3|m\nINFO|LINT|Y|b|1|2|3|m\r\n";
    for (label, stdout, checks, expected) in [
        ("none", pair, &["z"][..], 0),
        ("whole line", pair, &["x"], 22),
        ("two checks", pair, &["x", "y"], 45),
        ("unreadable", "INFO|LINT|X|a|1|2|3|m\nbad", &["x"], 0),
        ("unicode and escape", "INFO|LINT|X|a\\|b|1|2|3|é", &["x"], 24),
    ] {
        assert_eq!(dart_answered(stdout, checks), expected, "{label}");
    }
}
