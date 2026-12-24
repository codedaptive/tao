// codechi:test zut
use super::{Diagnostic, read_diagnostic};

#[test]
fn read_diagnostic_cases() {
    for (text, expected) in [
        (r"INFO|LINT|X|a\|b|12|4|3|msg", Some(Diagnostic {
            code: "X".into(), path: "a|b".into(), number: 12, col: 4, what: "msg".into(),
        })),
        ("INFO|LINT|X|a|1|2|3", None),
        ("INFO|LINT|X|a|1|2|3|msg|extra", None),
        ("INFO|LINT|X|a|0|4294967295|3|msg", Some(Diagnostic {
            code: "X".into(), path: "a".into(), number: 0, col: 4294967295, what: "msg".into(),
        })),
        ("INFO|LINT|X|a|4294967295|0|3|msg", Some(Diagnostic {
            code: "X".into(), path: "a".into(), number: 4294967295, col: 0, what: "msg".into(),
        })),
        ("INFO|LINT|X|a|4294967296|1|3|msg", None),
        ("INFO|LINT|X|a|1|4294967296|3|msg", None),
        ("INFO|LINT|X|a|z|2|3|msg", None),
        ("INFO|LINT|X|a|1|z|3|msg", None),
    ] {
        assert_eq!(read_diagnostic(text), expected, "{text}");
    }
}
