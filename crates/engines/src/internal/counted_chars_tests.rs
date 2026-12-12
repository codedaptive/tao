use crate::counted_chars::counted_chars;
use crate::ruff::RUFF_PROJECT;
use procio::{Cmd, Output};
use rules::{Engine::*, Rule};

#[test]
fn counted_chars_by_engine_and_command() {
    let clippy = concat!(
        "{\"reason\":\"compiler-message\",\"message\":{\"code\":{\"code\":\"a_b\"}}}\n",
        "{\"reason\":\"compiler-message\",\"message\":{\"code\":{\"code\":\"x\"}}}\n",
        "{\"reason\":\"build-finished\"}\n",
    );
    let audit = r#"{"vulnerabilities":{"list":[{"advisory":{"id":"a"}},{"advisory":{"id":"b"}}]},"warnings":{}}"#;
    let detekt = r#"{"runs":[{"results":[{"ruleId":"detekt.complexity.LongMethod"},{"ruleId":"detekt.complexity.LargeClass"}]}]}"#;
    let vulture = "\na:1: unused class 'x' (90% confidence)\nb:2: unused import 'y' (90% confidence)";
    let mypy = "\n{\"severity\":\"error\",\"code\":\"a\"}\n{\"severity\":\"error\",\"code\":\"b\"}";
    let style = "note\n[{\"warnings\":[{\"rule\":\"a\"},{\"rule\":\"b\"}]}]";
    for (engine, id, arg, check, stdout, stderr, expected) in [
        (Ripgrep, "r", "", "needle", "match", "warning", 0),
        (SwiftLint, "s", "", "s", "né", "→", 3),
        (AstGrep, "a", "", "a", "ast", "!", 4),
        (Tessera, "t", "", "t", "tess", "!", 5),
        (GolangciLint, "g", "", "g", "go", "!!", 4),
        (Pylint, "p", "", "p", "pylint", "!", 7),
        (ClangTidy, "c", "", "c", "clang", "!", 6),
        (Git, "g", "", "g", "git", "!", 4),
        (Gitleaks, "l", "", "l", "leaks", "!!", 7),
        (Pmd, "p", "", "p", "pmd", "!", 4),
        (Rubocop, "r", "", "r", "ruby", "!", 5),
        (Phpstan, "p", "", "p", "php", "!", 4),
        (Vale, "v", "", "v", "vale", "!", 5),
        (Sqlfluff, "s", "", "s", "sql", "!", 4),
        (CargoMetadata, "m", "", "m", "cargo", "!", 6),
        (SwiftPackage, "s", "", "s", "swift", "!!", 7),
        (Ruff, "r", "--select=E", "E", r#"[{"code":"E711"}]"#, "!", 18),
        (Ruff, "r", "--extend-select=E", "E", r#"[{"code":"F401"}, {"code": "E711"}]"#, "!", 17),
        (Ruff, RUFF_PROJECT, "--select=F", "F", r#"[{"code":"F401"},{"code":"B006"}]"#, "!", 16),
        (Clippy, "c", "", "a-b", clippy, "!", 65),
        (Markdownlint, "m", "", "MD013", r#"[{"ruleNames":["MD013"]},{"ruleNames":["MD009"]}]"#, "!", 24),
        (ShellCheck, "s", "", "SC2086", r#"{"comments":[{"code":2086},{"code":2250}]}"#, "!", 14),
        (Actionlint, "a", "", "foo", r#"{"errors":[{"kind":"foo"},{"kind":"bar"}],"kinds":[]}"#, "!", 15),
        (Dart, "d", "", "x", "\nINFO|LINT|X|a|1|2|3|m\nINFO|LINT|Y|b|1|2|3|m", "!", 23),
        (Periphery, "p", "", "x", r#"[{"hints":["x","unused"]},{"hints":["other"]}]"#, "!", 25),
        (CargoAudit, "a", "", "a", audit, "!!", 25),
        (Vulture, "v", "", "V102", vulture, "!", 40),
        (Eslint, "e", "", "a", r#"[{"messages":[{"ruleId":"a"},{"ruleId":"b"}]}]"#, "!", 15),
        (Mypy, "m", "", "a", mypy, "!", 33),
        (Yamllint, "y", "", "a", "\na:1:2: [error] x (a)\r\nb:1:2: [warning] é (b)", "!", 23),
        (Hadolint, "h", "", "DL3001", r#"{"runs":[{"results":[{"ruleId":"DL1000"},{"ruleId":"DL3000"}]}]}"#, "!", 20),
        (Detekt, "d", "", "LongMethod", detekt, "!", 42),
        (Stylelint, "s", "", "a", "ignored", style, 17),
    ] {
        let rule = Rule::new(id, engine, check);
        let cmd = Cmd { args: vec!["check".into(), arg.into()], ..Cmd::new(id) };
        let out = Output { code: Some(1), stdout: stdout.into(), stderr: stderr.into() };
        assert_eq!(counted_chars(&rule, &cmd, &out, &[check]), expected, "{engine:?} {id} {arg}");
    }
}
