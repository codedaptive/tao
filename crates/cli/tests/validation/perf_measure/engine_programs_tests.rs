use super::engine_programs::engine_programs;
use super::engine_programs_of::engine_programs_of;
use rules::Engine;
use std::collections::HashSet;

#[test]
fn engine_programs_lists_each_non_git_program_once() {
    let mut programs = engine_programs();
    assert_eq!(programs.iter().collect::<HashSet<_>>().len(), programs.len());
    programs.sort();
    assert_eq!(
        programs,
        [
            "actionlint", "ast-grep", "cargo", "cargo-audit", "clang-tidy", "dart", "detekt", "eslint",
            "gitleaks", "golangci-lint", "hadolint", "markdownlint-cli2", "mypy", "periphery", "phpstan", "pmd",
            "pylint", "rg", "rubocop", "ruff", "shellcheck", "sqlfluff", "stylelint", "swift", "swiftlint", "ts",
            "vale", "vulture", "yamllint",
        ]
    );
}

#[test]
fn engine_programs_of_skips_git_and_lists_each_program_once() {
    for (engines, expected) in [
        (vec![Engine::Git], vec![]),
        (vec![Engine::Clippy, Engine::Git, Engine::Ruff, Engine::Clippy], vec!["cargo", "ruff"]),
        (vec![Engine::AstGrep, Engine::SwiftLint], vec!["ast-grep", "swiftlint"]),
    ] {
        assert_eq!(engine_programs_of(&engines), expected, "{engines:?}");
    }
}
