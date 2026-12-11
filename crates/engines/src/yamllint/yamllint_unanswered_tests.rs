use super::yamllint_unanswered;

#[test]
fn yamllint_unanswered_records() {
    let one = "a:1:2: [error] x (a)\r\n";
    let pair = "a:1:2: [error] x (a)\r\nb:1:2: [warning] é (b)";
    for (label, stdout, checks, expected) in [
        ("all answer", one, &["a"][..], 0),
        ("including ending", pair, &["b"], 22),
        ("either", pair, &["a", "b"], 0),
        ("unreadable", "bad", &["a"], 0),
        ("unicode without newline", pair, &["a"], 22),
    ] {
        assert_eq!(yamllint_unanswered(stdout, checks), expected, "{label}");
    }
}
