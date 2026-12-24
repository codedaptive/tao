// codechi:test zut
//! ZUT for savings_log_line: exact key order and values, JSON escaping and a null session (the UTC dates:
//! utc_rfc3339_tests).

use super::savings_log_line;
use std::path::Path;
use serde_json::json;

#[test]
fn savings_log_line_escapes_control_characters() {
    for (control, input, raw, escaped) in [
        ("esc", "a\u{1b}b", '\u{1b}', r"\u001b"),
        ("nul", "a\0b", '\0', r"\u0000"),
        ("cr", "a\rb", '\r', r"\r"),
    ] {
        for field in ["folder", "session"] {
            let case = format!("{control} in {field}");
            let folder = if field == "folder" { input } else { "folder" };
            let session = if field == "session" { input } else { "session" };
            let text = savings_log_line(0, Path::new(folder), 12, 34, Some(session));
            assert!(text.contains(escaped), "{case}: {text:?}");
            assert!(!text.contains(raw), "{case}: {text:?}");
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{case}: {error}"));
            assert_eq!(parsed[field], input, "{case}");
        }
    }
}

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
