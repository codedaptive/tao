use super::engine_programs::engine_programs;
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
