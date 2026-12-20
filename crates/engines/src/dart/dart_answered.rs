use super::dart_diagnostics;
use crate::answered_chars::answered_chars;
use procio::Output;

pub(crate) fn dart_answered(out: &Output, checks: &[&str]) -> usize {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let Ok(diagnostics) = dart_diagnostics(out, &stdout) else { return 0 };
    answered_chars(diagnostics.into_iter().map(|(line, d)| {
        (line, Some(checks.iter().any(|check| d.code.eq_ignore_ascii_case(check))))
    }))
}
