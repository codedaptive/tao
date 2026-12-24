use crate::ruff::RUFF_PROJECT;
use ports::{Cmd, Output};
use rules::{Engine, Rule};

pub(crate) fn counted_chars(rule: &Rule, cmd: &Cmd, out: &Output, checks: &[&str]) -> usize {
    let stderr = String::from_utf8_lossy(&out.stderr);
    if rule.engine == Engine::Stylelint {
        return crate::stylelint::stylelint_counted(&stderr, checks);
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    answered(rule, cmd, out, &stdout, checks).unwrap_or_else(|| stdout.chars().count())
        + stderr.chars().count()
}

fn answered(rule: &Rule, cmd: &Cmd, out: &Output, stdout: &str, checks: &[&str]) -> Option<usize> {
    match rule.engine {
        Engine::Dart => Some(crate::dart::dart_answered(out, checks)),
        Engine::Mypy => Some(crate::mypy::mypy_answered(out, checks)),
        Engine::Ruff => (rule.id == RUFF_PROJECT
            || cmd.args.iter().any(|arg| arg.as_encoded_bytes().starts_with(b"--extend-select=")))
            .then(|| crate::ruff::ruff_answered(stdout, checks)),
        Engine::Clippy => Some(crate::clippy::clippy_answered(stdout, checks)),
        Engine::Markdownlint => Some(crate::markdownlint_cli2::markdownlint_answered(stdout, checks)),
        Engine::ShellCheck => Some(crate::shellcheck::shellcheck_answered(stdout, checks)),
        Engine::Actionlint => Some(crate::actionlint::actionlint_answered(stdout, checks)),
        Engine::Periphery => Some(crate::periphery::periphery_answered(stdout, checks)),
        Engine::CargoAudit => Some(crate::cargo_audit::cargo_audit_answered(stdout, checks)),
        Engine::Vulture => Some(crate::vulture::vulture_answered(stdout, checks)),
        Engine::Eslint => Some(crate::eslint::eslint_answered(stdout, checks)),
        Engine::Yamllint => Some(crate::yamllint::yamllint_answered(stdout, checks)),
        Engine::Hadolint => Some(crate::hadolint::hadolint_answered(stdout, checks)),
        Engine::Detekt => Some(crate::detekt::detekt_answered(stdout, checks)),
        Engine::SwiftLint | Engine::AstGrep | Engine::Tessera | Engine::GolangciLint
        | Engine::Pylint | Engine::ClangTidy | Engine::Git | Engine::Gitleaks | Engine::Pmd
        | Engine::Rubocop | Engine::Phpstan | Engine::Vale | Engine::Sqlfluff
        | Engine::CargoMetadata | Engine::SwiftPackage | Engine::Ripgrep | Engine::Stylelint => None,
    }
}
