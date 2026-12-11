use crate::counted_chars::counted_chars;
use procio::Output;
use rules::Engine;

#[test]
fn counted_chars_keeps_the_streams_except_unanswered_records() {
    let markdown = r#"[{"ruleNames":["MD013"]},{"ruleNames":["MD009"]}]"#;
    let style = r#"[{"warnings":[{"rule":"other"}]}]"#;
    for (engine, stdout, stderr, checks, expected) in [
        (Engine::SwiftLint, "abc", "de", &["line_length"][..], 5),
        (Engine::Markdownlint, markdown, "!", &["MD013"], 27),
        (Engine::Markdownlint, markdown, "!", &["MD013", "MD009"], 50),
        (Engine::Stylelint, "ok", style, &["color-no-invalid-hex"], 19),
        (Engine::SwiftLint, "né", "→", &["line_length"], 3),
    ] {
        let out = Output { code: Some(1), stdout: stdout.into(), stderr: stderr.into() };
        assert_eq!(counted_chars(engine, &out, checks), expected, "{engine:?} {checks:?} {stdout}");
    }
}
