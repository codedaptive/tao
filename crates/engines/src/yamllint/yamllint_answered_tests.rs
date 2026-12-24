// codechi:test zut
use super::yamllint_answered;

#[test]
fn yamllint_answered_records() {
    let one = "a:1:2: [error] x (a)\r\n";
    let pair = "a:1:2: [error] x (a)\r\nb:1:2: [warning] é (b)";
    for (label, stdout, checks, expected) in [
        ("CRLF", one, &["a"][..], 22),
        ("unicode", pair, &["b"], 22),
        ("blank between", &format!("{one}\n{one}"), &["a"], 44),
        ("both", pair, &["a", "b"], 44),
        ("no match", pair, &["other"], 0),
        ("unreadable", "bad", &["a"], 0),
        ("counted then unreadable", "a:1:2: [error] x (a)\nbad\na:1:2: [error] x (a)\n", &["a"], 21),
    ] {
        assert_eq!(yamllint_answered(stdout, checks), expected, "{label}");
    }
}
