use procio::Output;
use rules::Engine;

pub(crate) fn counted_chars(engine: Engine, out: &Output, checks: &[&str]) -> usize {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let unanswered = match engine {
        Engine::Clippy => crate::clippy::clippy_unanswered(&stdout, checks),
        Engine::Ruff => crate::ruff::ruff_unanswered(&stdout, checks),
        Engine::Markdownlint => crate::markdownlint_cli2::markdownlint_unanswered(&stdout, checks),
        Engine::ShellCheck => crate::shellcheck::shellcheck_unanswered(&stdout, checks),
        Engine::Actionlint => crate::actionlint::actionlint_unanswered(&stdout, checks),
        Engine::Dart => crate::dart::dart_unanswered(&stdout, checks),
        Engine::Periphery => crate::periphery::periphery_unanswered(&stdout, checks),
        Engine::CargoAudit => crate::cargo_audit::cargo_audit_unanswered(&stdout, checks),
        Engine::Vulture => crate::vulture::vulture_unanswered(&stdout, checks),
        Engine::Eslint => crate::eslint::eslint_unanswered(&stdout, checks),
        Engine::Mypy => crate::mypy::mypy_unanswered(&stdout, checks),
        Engine::Yamllint => crate::yamllint::yamllint_unanswered(&stdout, checks),
        Engine::Hadolint => crate::hadolint::hadolint_unanswered(&stdout, checks),
        Engine::Detekt => crate::detekt::detekt_unanswered(&stdout, checks),
        Engine::Stylelint => crate::stylelint::stylelint_unanswered(&stderr, checks),
        Engine::SwiftLint | Engine::AstGrep | Engine::Tessera | Engine::GolangciLint | Engine::Pylint
        | Engine::ClangTidy | Engine::Git | Engine::Gitleaks | Engine::Pmd | Engine::Rubocop | Engine::Phpstan
        | Engine::Vale | Engine::Sqlfluff | Engine::CargoMetadata | Engine::SwiftPackage => 0,
    };
    (stdout.chars().count() + stderr.chars().count()).saturating_sub(unanswered)
}
