// codechi:test zut

use super::engine_value::engine_value;
use crate::{Engine, Problem};
use toml::de::DeTable;

/// `engine_value` on the whole of `text` as one table, the header taken to start at byte `at`.
fn read(text: &str, at: usize) -> (Option<Engine>, Vec<Problem>) {
    let doc = DeTable::parse(text).unwrap();
    let mut out = Vec::new();
    (engine_value(text, doc.get_ref(), at, &mut out), out)
}

#[test]
fn an_absent_engine_is_none_with_a_problem_at_the_header() {
    let (engine, out) = read("id = \"r\"\n", 0);
    assert_eq!(engine, None);
    assert_eq!(
        out,
        vec![Problem {
            line: 1,
            col: 1,
            what: "[[rule]] is missing `engine`".to_string(),
            fix: "Add `engine = \"...\"` to this [[rule]].".to_string(),
        }]
    );
}

#[test]
fn a_known_engine_is_read() {
    for (name, expected) in [
        ("ast-grep", Engine::AstGrep),
        ("ting", Engine::Tessera),
        ("shellcheck", Engine::ShellCheck),
        ("sqlfluff", Engine::Sqlfluff),
        ("cargo-metadata", Engine::CargoMetadata),
        ("swift-package", Engine::SwiftPackage),
        ("ripgrep", Engine::Ripgrep),
    ] {
        let (engine, out) = read(&format!("engine = \"{name}\"\n"), 0);
        assert_eq!(engine, Some(expected), "{name:?}, {expected:?}");
        assert_eq!(out, vec![], "{name:?}, {expected:?}");
    }
}

#[test]
fn an_unknown_engine_is_none_with_a_problem_at_the_value() {
    let fix = concat!(
        "Use one of: clippy, swiftlint, ruff, ast-grep, ting, golangci-lint, pylint, clang-tidy, ",
        "shellcheck, git, vulture, periphery, gitleaks, cargo-audit, eslint, mypy, pmd, detekt, ",
        "rubocop, phpstan, dart, markdownlint, yamllint, actionlint, hadolint, vale, stylelint, ",
        "sqlfluff, cargo-metadata, swift-package, ripgrep."
    );
    for (label, text, line, what, fix) in [
        (
            "unknown name",
            "id = \"r\"\nengine = \"lint\"\n",
            2,
            "unknown engine \"lint\"",
            fix,
        ),
        (
            "tessera is unknown",
            "engine = \"tessera\"\n",
            1,
            "unknown engine \"tessera\"",
            fix,
        ),
        (
            "non-string",
            "engine = 7",
            1,
            "`engine` must be a string, not integer",
            "Write `engine` as a string.",
        ),
    ] {
        let (engine, out) = read(text, 0);
        assert_eq!(engine, None, "{label}");
        assert_eq!(out, vec![Problem { line, col: 10, what: what.into(), fix: fix.into() }], "{label}");
    }
}
