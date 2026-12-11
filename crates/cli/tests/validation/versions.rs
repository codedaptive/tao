//! `VERSIONS`: the program and arguments that print each engine's version, for `write_head_into`'s head lines.

use rules::Engine;

/// swift-package's program: on macOS Apple's /usr/bin/swift, since a codeteam shim sits first on the PATH there; on
/// Linux and Windows the swift the workflow installs, found on the PATH.
const SWIFT: &str = if cfg!(target_os = "macos") { "/usr/bin/swift" } else { "swift" };

/// For each engine `write_head_into`'s RULES names, by its rule-file name: the program it runs as (engines' `program`,
/// swift-package's `SWIFT`) and the arguments that print its version. `cctao rules` lists only RULES' engines, so an
/// engine it lists must be here; one added to RULES is added here too. Ting's is asked only once `cctao` says
/// Ting is available, which it does not yet.
pub const VERSIONS: [(&str, &str, &[&str]); 30] = [
    ("clippy", "cargo", &["clippy", "--version"]),
    ("swiftlint", "swiftlint", &["version"]),
    ("ruff", "ruff", &["--version"]),
    ("ast-grep", "ast-grep", &["--version"]),
    ("golangci-lint", "golangci-lint", &["--version"]),
    ("pylint", "pylint", &["--version"]),
    ("clang-tidy", "clang-tidy", &["--version"]),
    ("vulture", "vulture", &["--version"]),
    ("periphery", "periphery", &["version"]),
    ("gitleaks", "gitleaks", &["version"]),
    ("cargo-audit", "cargo-audit", &["--version"]),
    ("eslint", "eslint", &["--version"]),
    ("mypy", "mypy", &["--version"]),
    ("pmd", "pmd", &["--version"]),
    ("detekt", "detekt", &["--version"]),
    ("rubocop", "rubocop", &["--force-default-config", "--version"]),
    ("phpstan", "phpstan", &["--version"]),
    ("dart", "dart", &["--suppress-analytics", "--version"]),
    ("markdownlint", "markdownlint-cli2", &["--help"]),
    ("yamllint", "yamllint", &["--version"]),
    ("actionlint", "actionlint", &["-version"]),
    ("hadolint", "hadolint", &["--version"]),
    ("vale", "vale", &["--version"]),
    ("stylelint", "stylelint", &["--version"]),
    ("sqlfluff", "sqlfluff", &["--version"]),
    ("shellcheck", "shellcheck", &["--version"]),
    ("git", "git", &["--version"]),
    ("cargo-metadata", "cargo", &["--version"]),
    ("swift-package", SWIFT, &["--version"]),
    (Engine::Tessera.name(), "ts", &["--version"]),
];
