// codechi:test zut
use super::dart_answered;
use procio::Output;

#[test]
fn dart_answered_counts_records() {
    let pair = "INFO|LINT|X|a|1|2|3|m\nINFO|LINT|Y|b|1|2|3|m\r\n";
    for (label, code, stdout, checks, expected) in [
        ("none", Some(0), pair, &["z"][..], 0),
        ("whole line", Some(2), pair, &["x"], 22),
        ("two checks", Some(3), pair, &["x", "y"], 45),
        ("counted then unreadable rejects the output", Some(0), "INFO|LINT|X|a|1|2|3|m\nbad\nINFO|LINT|X|a|1|2|3|m\n", &["x"], 0),
        ("unreadable", Some(0), "bad", &["x"], 0),
        ("bad number rejects the output", Some(0), "INFO|LINT|X|a|1|2|3|m\nINFO|LINT|X|a|z|2|3|m\nINFO|LINT|X|a|1|2|3|m\n", &["x"], 0),
        ("unicode and escape", Some(0), "INFO|LINT|X|a\\|b|1|2|3|é", &["x"], 24),
        ("exit 1", Some(1), pair, &["x"], 0),
        ("signal", None, pair, &["x"], 0),
    ] {
        let out = Output { code, stdout: stdout.into(), stderr: Vec::new() };
        assert_eq!(dart_answered(&out, checks), expected, "{label}");
    }
}
