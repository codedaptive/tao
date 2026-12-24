use crate::ruff::RUFF_PROJECT;
use ports::{Cmd, Output};
use rules::{Engine, Rule};

const STDOUT_ANSWERED: [(Engine, fn(&str, &[&str]) -> usize); 11] = [
    (Engine::Clippy, crate::clippy::clippy_answered),
    (Engine::Markdownlint, crate::markdownlint_cli2::markdownlint_answered),
    (Engine::ShellCheck, crate::shellcheck::shellcheck_answered),
    (Engine::Actionlint, crate::actionlint::actionlint_answered),
    (Engine::Periphery, crate::periphery::periphery_answered),
    (Engine::CargoAudit, crate::cargo_audit::cargo_audit_answered),
    (Engine::Vulture, crate::vulture::vulture_answered),
    (Engine::Eslint, crate::eslint::eslint_answered),
    (Engine::Yamllint, crate::yamllint::yamllint_answered),
    (Engine::Hadolint, crate::hadolint::hadolint_answered),
    (Engine::Detekt, crate::detekt::detekt_answered),
];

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
        engine => STDOUT_ANSWERED
            .iter()
            .find(|(candidate, _)| *candidate == engine)
            .map(|(_, count)| count(stdout, checks)),
    }
}
