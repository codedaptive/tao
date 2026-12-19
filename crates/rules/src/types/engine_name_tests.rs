// codechi:test zit
//! ZUT for engine_name.rs: each engine's rule-file name.

use super::Engine;

const CLIPPY_NAME: &str = Engine::Clippy.name();

#[test]
fn name_is_usable_in_const_context() {
    assert_eq!(CLIPPY_NAME, "clippy");
}

#[test]
fn each_engine_has_its_rule_file_name() {
    for (engine, name) in [
        (Engine::Clippy, "clippy"),
        (Engine::SwiftLint, "swiftlint"),
        (Engine::Ruff, "ruff"),
        (Engine::AstGrep, "ast-grep"),
        (Engine::Tessera, "ting"),
        (Engine::GolangciLint, "golangci-lint"),
        (Engine::Pylint, "pylint"),
        (Engine::ClangTidy, "clang-tidy"),
        (Engine::ShellCheck, "shellcheck"),
        (Engine::Git, "git"),
        (Engine::Vulture, "vulture"),
        (Engine::Periphery, "periphery"),
        (Engine::Gitleaks, "gitleaks"),
        (Engine::CargoAudit, "cargo-audit"),
        (Engine::Eslint, "eslint"),
        (Engine::Mypy, "mypy"),
        (Engine::Pmd, "pmd"),
        (Engine::Detekt, "detekt"),
        (Engine::Rubocop, "rubocop"),
        (Engine::Phpstan, "phpstan"),
        (Engine::Dart, "dart"),
        (Engine::Markdownlint, "markdownlint"),
        (Engine::Yamllint, "yamllint"),
        (Engine::Actionlint, "actionlint"),
        (Engine::Hadolint, "hadolint"),
        (Engine::Vale, "vale"),
        (Engine::Stylelint, "stylelint"),
        (Engine::Sqlfluff, "sqlfluff"),
        (Engine::CargoMetadata, "cargo-metadata"),
        (Engine::SwiftPackage, "swift-package"),
        (Engine::Ripgrep, "ripgrep"),
    ] {
        assert_eq!(engine.name(), name, "{engine:?}, {name:?}");
    }
}
