// codechi:test zut
//! ZUT for write_failure.rs: the usage error on stderr, the `--json` object on stdout, and exit 2.

use super::failing_out::FailingOut;
use super::write_failure::write_failure;
use crate::UsageError;

#[test]
fn json_failure_escapes_control_characters() {
    for (control, input, raw, escaped) in [
        ("esc", "a\u{1b}b", '\u{1b}', r"\u001b"),
        ("nul", "a\0b", '\0', r"\u0000"),
        ("cr", "a\rb", '\r', r"\r"),
        ("del", "a\u{7f}b", '\u{7f}', r"\u007f"),
        ("csi", "a\u{9b}b", '\u{9b}', r"\u009b"),
    ] {
        for field in ["error", "next"] {
            let case = format!("{control} in {field}");
            let usage = UsageError {
                what: if field == "error" { input } else { "error" }.to_string(),
                fix: if field == "next" { input } else { "fix" }.to_string(),
            };
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(write_failure(&usage, true, &mut out, &mut err), 2, "{case}");
            let text = String::from_utf8(out).unwrap();
            assert!(text.contains(escaped), "{case}: missing escape");
            assert!(!text.contains(raw), "{case}: raw control character");
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(parsed[field], input, "{case}: round trip");
        }
    }
}

fn usage_error() -> UsageError {
    UsageError { what: "no rule file at /repo/tao.toml".to_string(), fix: "Write tao.toml.".to_string() }
}

#[test]
fn text_writes_the_error_on_stderr_only_and_returns_2() {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = write_failure(&usage_error(), false, &mut out, &mut err);
    assert_eq!(code, 2);
    assert_eq!(String::from_utf8(out).unwrap(), "");
    assert_eq!(
        String::from_utf8(err).unwrap(),
        "cctao: no rule file at /repo/tao.toml\nnext: Write tao.toml.\n"
    );
}

#[test]
fn failed_json_output_preserves_the_usage_error() {
    let mut out = FailingOut::after(0);
    let mut err = Vec::new();
    assert_eq!(write_failure(&usage_error(), true, &mut out, &mut err), 2);
    assert_eq!(err, b"cctao: no rule file at /repo/tao.toml\nnext: Write tao.toml.\n");
}

#[test]
fn json_also_writes_the_one_line_object_on_stdout() {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = write_failure(&usage_error(), true, &mut out, &mut err);
    assert_eq!(code, 2);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "{\"error\":\"no rule file at /repo/tao.toml\",\"exit\":2,\"next\":\"Write tao.toml.\"}\n"
    );
    assert_eq!(
        String::from_utf8(err).unwrap(),
        "cctao: no rule file at /repo/tao.toml\nnext: Write tao.toml.\n"
    );
}
