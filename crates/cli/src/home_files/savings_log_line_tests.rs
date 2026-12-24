// codechi:test zut
//! ZUT for savings_log_line: exact key order and values, JSON escaping and a null session (the UTC dates:
//! utc_rfc3339_tests).

use super::savings_log_line;
use std::path::Path;
use serde_json::json;

#[test]
fn savings_contract_line_has_exact_keys_order_values_and_escaping() {
    for (folder, session, expected) in [
        ("/work/repo", Some("session-1"), r#"{"time":"1970-01-01T00:00:00Z","folder":"/work/repo","verb":"check","output_tokens":12,"baseline_tokens":34,"session":"session-1"}"#),
        ("/work/a\"b", Some("quote\"slash\\"), r#"{"time":"1970-01-01T00:00:00Z","folder":"/work/a\"b","verb":"check","output_tokens":12,"baseline_tokens":34,"session":"quote\"slash\\"}"#),
        ("/work/repo", None, r#"{"time":"1970-01-01T00:00:00Z","folder":"/work/repo","verb":"check","output_tokens":12,"baseline_tokens":34,"session":null}"#),
    ] {
        let line = savings_log_line(0, Path::new(folder), 12, 34, session);
        assert_eq!(line, expected);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&line).unwrap(), json!({
            "time":"1970-01-01T00:00:00Z", "folder":folder, "verb":"check", "output_tokens":12, "baseline_tokens":34, "session":session
        }));
    }
}

#[cfg(unix)]
#[test]
fn savings_log_line_writes_invalid_folder_bytes_lossily() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let folder = Path::new(OsStr::from_bytes(b"/work/\xff"));
    assert_eq!(
        savings_log_line(0, folder, 12, 34, None),
        r#"{"time":"1970-01-01T00:00:00Z","folder":"/work/�","verb":"check","output_tokens":12,"baseline_tokens":34,"session":null}"#
    );
}
