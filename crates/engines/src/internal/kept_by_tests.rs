// codechi:test rit
//! Unit tests for kept_by.rs: one row per branch, each predicate asked about file names written by hand.

use crate::kept_by::kept_by;
use rules::Engine;
use std::path::Path;

#[test]
fn kept_by_cases() {
    let cases: [(&str, Engine, &str, bool); 12] = [
        ("engine_keep's: yamllint keeps YAML", Engine::Yamllint, "ci.yml", true),
        ("engine_keep's: yamllint leaves Python", Engine::Yamllint, "a.py", false),
        ("clippy keeps a Rust source", Engine::Clippy, "src/lib.rs", true),
        ("clippy leaves Cargo.toml", Engine::Clippy, "Cargo.toml", false),
        ("ruff keeps pyproject.toml", Engine::Ruff, "py/pyproject.toml", true),
        ("ruff leaves a text file", Engine::Ruff, "py/d.txt", false),
        ("pylint keeps a stub", Engine::Pylint, "py/b.pyi", true),
        ("pylint leaves a notebook", Engine::Pylint, "py/c.ipynb", false),
        ("vulture keeps a .py", Engine::Vulture, "py/a.py", true),
        ("vulture leaves a stub", Engine::Vulture, "py/b.pyi", false),
        ("every file: swiftlint", Engine::SwiftLint, "app/Info.plist", true),
        ("every file: shellcheck", Engine::ShellCheck, "bin/deploy", true),
    ];
    for (label, engine, path, expected) in cases {
        assert_eq!(kept_by(engine)(Path::new(path)), expected, "{label}");
    }
}
