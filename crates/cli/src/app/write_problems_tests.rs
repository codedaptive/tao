// codechi:test zut
//! ZUT for write_problems.rs: one problem as text and as the `--json` object, each with exit 2.

use super::failing_out::FailingOut;
use super::write_problems::write_problems;
use rules::Problem;
use std::path::Path;

#[test]
fn json_problems_escape_control_characters() {
    for (case, path, what, raw, escaped) in [
        ("esc in next path", "before\u{1b}after", "version must be 1", '\u{1b}', r"\u001b"),
        ("nul in next path", "before\0after", "version must be 1", '\0', r"\u0000"),
        ("cr in next path", "before\rafter", "version must be 1", '\r', r"\r"),
        ("del in next path", "before\u{7f}after", "version must be 1", '\u{7f}', r"\u007f"),
        ("csi in next path", "before\u{9b}after", "version must be 1", '\u{9b}', r"\u009b"),
        ("del in what", "/repo/tao.toml", "before\u{7f}after", '\u{7f}', r"\u007f"),
        ("csi in what", "/repo/tao.toml", "before\u{9b}after", '\u{9b}', r"\u009b"),
    ] {
        let mut problems = one_problem();
        problems[0].what = what.to_string();
        let mut out = Vec::new();
        assert_eq!(write_problems(Path::new(path), &problems, true, &mut out), 2, "{case}");
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains(escaped), "{case}: missing escape");
        assert!(!text.contains(raw), "{case}: raw control character");
        let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed["next"], format!("fix each problem listed for {path}"), "{case}: next round trip");
        assert_eq!(parsed["rule_file"], path, "{case}: rule_file round trip");
        assert_eq!(parsed["problems"][0]["what"], what, "{case}: what round trip");
    }
}

fn one_problem() -> Vec<Problem> {
    vec![Problem { line: 1, col: 11, what: "version must be 1".to_string(), fix: "Write version = 1.".to_string() }]
}

fn written(json: bool) -> (u8, String) {
    let mut out = Vec::new();
    let code = write_problems(Path::new("/repo/tao.toml"), &one_problem(), json, &mut out);
    (code, String::from_utf8(out).unwrap())
}

#[test]
fn partial_output_still_returns_2() {
    for (json, prefix) in [
        (false, "/repo/tao.toml:1:11  version"),
        (true, "{\"exit\":2,\"next\":\"fix each"),
    ] {
        let mut out = FailingOut::after(prefix.len());
        let code = write_problems(Path::new("/repo/tao.toml"), &one_problem(), json, &mut out);
        assert_eq!(code, 2, "json={json}");
        assert_eq!(out.written, prefix.as_bytes(), "json={json}");
    }
}

#[test]
fn text_is_each_problem_line_then_the_next_line() {
    assert_eq!(
        written(false),
        (
            2,
            "/repo/tao.toml:1:11  version must be 1  Write version = 1.\n\
             next: fix each problem listed for /repo/tao.toml\n"
                .to_string()
        )
    );
}

#[test]
fn json_is_the_problems_object_with_exit_and_next_on_one_line() {
    assert_eq!(
        written(true),
        (
            2,
            "{\"exit\":2,\"next\":\"fix each problem listed for /repo/tao.toml\",\
             \"problems\":[{\"col\":11,\"fix\":\"Write version = 1.\",\"line\":1,\"what\":\"version must be 1\"}],\
             \"rule_file\":\"/repo/tao.toml\"}\n"
                .to_string()
        )
    );
}
