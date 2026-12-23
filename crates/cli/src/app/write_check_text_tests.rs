// codechi:test zut
use super::failing_out::FailingOut;
use super::write_check_text::write_check_text;
use crate::RuleCount;

#[test]
fn write_check_text_propagates_write_errors() {
    let counted = [RuleCount { rule: "r".into(), engine: "ruff".into(), chars: 40, ran: true }];
    for (case, limit, line_on, counts, ok, expected) in [
        ("body", 20, false, &[][..], true, &b"body\n"[..]),
        ("body fails", 2, false, &[][..], false, &b"bo"[..]),
        ("savings fails first", 0, true, &counted[..], false, &b""[..]),
    ] {
        let mut out = FailingOut::after(limit);
        let result = write_check_text("body\n", counts, line_on, &mut out);
        assert_eq!(result.is_ok(), ok, "{case}");
        assert_eq!(out.written, expected, "{case}");
        if let Ok(saved) = result {
            assert_eq!((saved.output_chars, saved.engine_runs), (5, 0), "{case}");
        }
    }
}
