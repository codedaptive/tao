// codechi:test zut
use super::vulture_answered;

#[test]
fn vulture_answered_records() {
    let one = "a:1: unused class 'x' (90% confidence)\n";
    let pair = "a:1: unused class 'x' (90% confidence)\nβ:2: unused import 'y' (90% confidence)";
    for (label, stdout, checks, expected) in [
        ("newline", one, &["V102"][..], 39),
        ("unicode", pair, &["V104"], 39),
        ("blank between", &format!("{one}\n{one}"), &["V102"], 78),
        ("unknown kind between", &format!("{one}a:2: mystery (90% confidence)\n{one}"), &["V102"], 39),
        ("both", pair, &["V102", "V104"], 78),
        ("no match", pair, &["other"], 0),
        ("unreadable", "bad", &["V102"], 0),
        ("counted then unreadable", &format!("{one}bad\n{one}"), &["V102"], 39),
    ] {
        assert_eq!(vulture_answered(stdout, checks), expected, "{label}");
    }
}
