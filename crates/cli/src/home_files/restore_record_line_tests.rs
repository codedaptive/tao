// codechi:test zut
//! Tests for restore_record_line: the exact line, JSON escaping included.

use super::restore_record_line;

#[test]
fn restore_record_line_is_the_exact_json_line() {
    for (time, folder, import_time, expected) in [
        ("2026-12-11T10:00:00Z", "/work/repo", "2026-12-10T08:00:00Z", r#"{"folder":"/work/repo","import":"2026-12-10T08:00:00Z","kind":"restore","time":"2026-12-11T10:00:00Z"}"#),
        ("2026-12-11T10:00:00Z", "/work/a\"b", "2026-12-10T09:30:05Z", r#"{"folder":"/work/a\"b","import":"2026-12-10T09:30:05Z","kind":"restore","time":"2026-12-11T10:00:00Z"}"#),
    ] {
        assert_eq!(restore_record_line(time, folder, import_time), expected);
    }
}
