use super::vulture_unanswered;

#[test]
fn vulture_unanswered_records() {
    let one = "a:1: unused class 'x' (90% confidence)\n";
    let pair = "a:1: unused class 'x' (90% confidence)\nβ:2: unused import 'y' (90% confidence)";
    for (label, stdout, checks, expected) in [
        ("all answer", one, &["V102"][..], 0),
        ("including ending", pair, &["V104"], 39),
        ("either", pair, &["V102", "V104"], 0),
        ("unreadable", "bad", &["V102"], 0),
        ("unicode without newline", pair, &["V102"], 39),
    ] {
        assert_eq!(vulture_unanswered(stdout, checks), expected, "{label}");
    }
}
