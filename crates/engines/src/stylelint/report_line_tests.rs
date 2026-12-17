// codechi:test zut
use super::report_line;

#[test]
fn report_line_cases() {
    for (input, expected) in [
        ("[first]\n  [last] \r\ntail", Some("[last]")),
        ("Node warning [x]", None),
    ] {
        assert_eq!(report_line(input), expected, "{input}");
    }
}
