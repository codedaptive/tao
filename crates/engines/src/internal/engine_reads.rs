use crate::reads_at::ReadsAt;
use rules::{Engine, Rule};
use std::path::PathBuf;

pub(crate) fn engine_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    match rule.engine {
        Engine::Actionlint => crate::actionlint::actionlint_reads(rule, at),
        Engine::AstGrep => crate::ast_grep::ast_grep_reads(rule, at),
        Engine::CargoAudit => crate::cargo_audit::cargo_audit_reads(rule, at),
        Engine::CargoMetadata => crate::cargo_metadata::cargo_metadata_reads(rule, at),
        Engine::Clippy => crate::clippy::clippy_reads(rule, at),
        Engine::Dart => crate::dart::dart_reads(rule, at),
        Engine::Eslint => crate::eslint::eslint_reads(rule, at),
        Engine::Git => crate::git::git_reads(rule, at),
        Engine::Gitleaks => crate::gitleaks::gitleaks_reads(rule, at),
        Engine::GolangciLint => crate::golangci_lint::golangci_lint_reads(rule, at),
        Engine::Hadolint => crate::hadolint::hadolint_reads(rule, at),
        Engine::Markdownlint => crate::markdownlint_cli2::markdownlint_reads(rule, at),
        Engine::Mypy => crate::mypy::mypy_reads(rule, at),
        Engine::Phpstan => crate::phpstan::phpstan_reads(rule, at),
        Engine::Pylint => crate::pylint::pylint_reads(rule, at),
        Engine::Rubocop => crate::rubocop::rubocop_reads(rule, at),
        Engine::Ruff => crate::ruff::ruff_reads(rule, at),
        Engine::Sqlfluff => crate::sqlfluff::sqlfluff_reads(rule, at),
        Engine::Stylelint => crate::stylelint::stylelint_reads(rule, at),
        Engine::SwiftLint => crate::swiftlint::swiftlint_reads(rule, at),
        Engine::Vale => crate::vale::vale_reads(rule, at),
        Engine::Yamllint => crate::yamllint::yamllint_reads(rule, at),
        _ => Ok(Vec::new()),
    }
}
