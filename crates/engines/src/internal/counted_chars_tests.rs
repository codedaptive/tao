// codechi:test zut
use crate::counted_chars::counted_chars;
use crate::ruff::RUFF_PROJECT;
use procio::{Cmd, Output};
use rules::{Engine::*, Rule};

#[test]
fn counted_chars_by_engine_and_command() {
    let clippy = concat!(
        "{\"reason\":\"compiler-message\",\"message\":{\"message\":\"\",\"spans\":[],\"code\":{\"code\":\"a_b\"}}}\n",
        "{\"reason\":\"compiler-message\",\"message\":{\"message\":\"\",\"spans\":[],\"code\":{\"code\":\"x\"}}}\n",
        "{\"reason\":\"build-finished\",\"success\":true}\n",
    );
    let audit = r#"{"vulnerabilities":{"list":[{"advisory":{"id":"a"}},{"advisory":{"id":"b"}}]},"warnings":{}}"#;
    let detekt = r#"{"runs":[{"results":[{"ruleId":"detekt.complexity.LongMethod"},{"ruleId":"detekt.complexity.LargeClass"}]}]}"#;
    let vulture = "\na:1: unused class 'x' (90% confidence)\nb:2: unused import 'y' (90% confidence)";
    let mypy = "\n{\"file\":\"a\",\"line\":1,\"column\":0,\"message\":\"\",\"severity\":\"error\",\"code\":\"a\"}\n{\"file\":\"a\",\"line\":1,\"column\":0,\"message\":\"\",\"severity\":\"error\",\"code\":\"b\"}";
    let style = "note\n[{\"warnings\":[{\"rule\":\"a\"},{\"rule\":\"b\"}]}]";
    for (engine, id, arg, check, code, stdout, stderr, expected) in [
        (SwiftLint, "s", "", "s", 1, "né", "→", 3),
        (AstGrep, "a", "", "a", 1, "ast", "!", 4),
        (Tessera, "t", "", "t", 1, "tess", "!", 5),
        (GolangciLint, "g", "", "g", 1, "go", "!!", 4),
        (Pylint, "p", "", "p", 1, "pylint", "!", 7),
        (ClangTidy, "c", "", "c", 1, "clang", "!", 6),
        (Git, "g", "", "g", 1, "git", "!", 4),
        (Gitleaks, "l", "", "l", 1, "leaks", "!!", 7),
        (Pmd, "p", "", "p", 1, "pmd", "!", 4),
        (Rubocop, "r", "", "r", 1, "ruby", "!", 5),
        (Phpstan, "p", "", "p", 1, "php", "!", 4),
        (Vale, "v", "", "v", 1, "vale", "!", 5),
        (Sqlfluff, "s", "", "s", 1, "sql", "!", 4),
        (CargoMetadata, "m", "", "m", 1, "cargo", "!", 6),
        (SwiftPackage, "s", "", "s", 1, "swift", "!!", 7),
        (Ripgrep, "r", "", "r", 1, "rg", "!", 3),
        (Ruff, "r", "--select=E", "E", 1, r#"[{"code":"E711"}]"#, "!", 18),
        (Ruff, "r", "--extend-select=E", "E", 1, r#"[{"code":"F401"}, {"code": "E711"}]"#, "!", 17),
        (Ruff, RUFF_PROJECT, "--select=F", "F", 1, r#"[{"code":"F401"},{"code":"B006"}]"#, "!", 16),
        (Clippy, "c", "", "a-b", 1, clippy, "!", 89),
        (Markdownlint, "m", "", "MD013", 1, r#"[{"ruleNames":["MD013"]},{"ruleNames":["MD009"]}]"#, "!", 24),
        (ShellCheck, "s", "", "SC2086", 1, r#"{"comments":[{"code":2086},{"code":2250}]}"#, "!", 14),
        (Actionlint, "a", "", "foo", 1, r#"{"errors":[{"kind":"foo"},{"kind":"bar"}],"kinds":[]}"#, "!", 15),
        (Dart, "d", "", "x", 0, "\nINFO|LINT|X|a|1|2|3|m\nINFO|LINT|Y|b|1|2|3|m", "!", 23),
        (Periphery, "p", "", "x", 1, r#"[{"hints":["x","unused"]},{"hints":["other"]}]"#, "!", 25),
        (CargoAudit, "a", "", "a", 1, audit, "!!", 25),
        (Vulture, "v", "", "V102", 1, vulture, "!", 40),
        (Eslint, "e", "", "a", 1, r#"[{"messages":[{"ruleId":"a"},{"ruleId":"b"}]}]"#, "!", 15),
        (Mypy, "m", "", "a", 1, mypy, "!", 77),
        (Yamllint, "y", "", "a", 1, "\na:1:2: [error] x (a)\r\nb:1:2: [warning] é (b)", "!", 23),
        (Hadolint, "h", "", "DL3001", 1, r#"{"runs":[{"results":[{"ruleId":"DL1000"},{"ruleId":"DL3000"}]}]}"#, "!", 20),
        (Detekt, "d", "", "LongMethod", 1, detekt, "!", 42),
        (Stylelint, "s", "", "a", 1, "ignored", style, 17),
        (Clippy, "clippy gate", "", "a-b", 1, r#"{"reason":"compiler-message","message":{"message":"","spans":[],"code":{"code":"a_b"}}}"#, "é!", 2),
        (Mypy, "mypy gate", "", "a", 2, mypy, "é!", 2),
        (Dart, "dart gate", "", "x", 1, "INFO|LINT|X|a|1|2|3|m\n", "é!", 2),
    ] {
        let rule = Rule::new(id, engine, check);
        let cmd = Cmd { args: vec!["check".into(), arg.into()], ..Cmd::new(id) };
        let out = Output { code: Some(code), stdout: stdout.into(), stderr: stderr.into() };
        assert_eq!(counted_chars(&rule, &cmd, &out, &[check]), expected, "{engine:?} {id} {arg}");
    }
}
