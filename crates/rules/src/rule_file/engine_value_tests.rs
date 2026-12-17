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
    let (engine, out) = read("id = \"r\"\nengine = \"lint\"\n", 0);
    assert_eq!(engine, None);
    let fix = concat!(
        "Use one of: clippy, swiftlint, ruff, ast-grep, ting, golangci-lint, pylint, clang-tidy, ",
        "shellcheck, git, vulture, periphery, gitleaks, cargo-audit, eslint, mypy, pmd, detekt, ",
        "rubocop, phpstan, dart, markdownlint, yamllint, actionlint, hadolint, vale, stylelint, ",
        "sqlfluff, cargo-metadata, swift-package, ripgrep."
    );
    assert_eq!(
        out,
        vec![Problem {
            line: 2,
            col: 10,
            what: "unknown engine \"lint\"".to_string(),
            fix: fix.to_string(),
        }]
    );
}

#[test]
fn a_non_string_engine_is_rejected_at_the_value() {
    let expected = Problem {
        line: 1,
        col: 10,
        what: "`engine` must be a string, not integer".into(),
        fix: "Write `engine` as a string.".into(),
    };
    assert_eq!(read("engine = 7", 0), (None, vec![expected]));
}
