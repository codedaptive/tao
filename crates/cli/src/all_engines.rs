pub(crate) const ALL_ENGINES: [rules::Engine; 31] = {
    use rules::Engine::*;
    [
        Clippy, SwiftLint, Ruff, AstGrep, Tessera, GolangciLint, Pylint, ClangTidy, ShellCheck, Git, Vulture,
        Periphery, Gitleaks, CargoAudit, Eslint, Mypy, Pmd, Detekt, Rubocop, Phpstan, Dart, Markdownlint, Yamllint,
        Actionlint, Hadolint, Vale, Stylelint, Sqlfluff, CargoMetadata, SwiftPackage, Ripgrep,
    ]
};
