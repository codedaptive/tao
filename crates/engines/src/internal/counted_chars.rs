use crate::ruff::RUFF_PROJECT;
use procio::{Cmd, Output};
use rules::{Engine, Rule};

pub(crate) fn counted_chars(rule: &Rule, cmd: &Cmd, out: &Output, checks: &[&str]) -> usize {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let counted = match rule.engine {
        Engine::Clippy => crate::clippy::clippy_answered(&stdout, checks),
        Engine::Ruff if rule.id == RUFF_PROJECT
            || cmd.args.iter().any(|arg| arg.as_encoded_bytes().starts_with(b"--extend-select=")) =>
        {
            crate::ruff::ruff_answered(&stdout, checks)
        }
        Engine::Ruff => stdout.chars().count(),
        Engine::Markdownlint => crate::markdownlint_cli2::markdownlint_answered(&stdout, checks),
        Engine::ShellCheck => crate::shellcheck::shellcheck_answered(&stdout, checks),
        Engine::Actionlint => crate::actionlint::actionlint_answered(&stdout, checks),
        Engine::Dart => crate::dart::dart_answered(&stdout, checks),
        Engine::Periphery => crate::periphery::periphery_answered(&stdout, checks),
        Engine::CargoAudit => crate::cargo_audit::cargo_audit_answered(&stdout, checks),
        Engine::Vulture => crate::vulture::vulture_answered(&stdout, checks),
        Engine::Eslint => crate::eslint::eslint_answered(&stdout, checks),
        Engine::Mypy => crate::mypy::mypy_answered(&stdout, checks),
        Engine::Yamllint => crate::yamllint::yamllint_answered(&stdout, checks),
        Engine::Hadolint => crate::hadolint::hadolint_answered(&stdout, checks),
        Engine::Detekt => crate::detekt::detekt_answered(&stdout, checks),
        Engine::Stylelint => return crate::stylelint::stylelint_counted(&stderr, checks),
        Engine::SwiftLint | Engine::AstGrep | Engine::Tessera | Engine::GolangciLint | Engine::Pylint
        | Engine::ClangTidy | Engine::Git | Engine::Gitleaks | Engine::Pmd | Engine::Rubocop | Engine::Phpstan
        | Engine::Vale | Engine::Sqlfluff | Engine::CargoMetadata | Engine::SwiftPackage => stdout.chars().count(),
        #[allow(unreachable_patterns)]
        _ => return 0,
    };
    counted + stderr.chars().count()
}
