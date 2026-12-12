use super::parse_hadolint::PARSE_FAILURE;
use crate::sarif::sarif_answered;

pub(crate) fn hadolint_answered(stdout: &str, checks: &[&str]) -> usize {
    if checks.is_empty() {
        return 0;
    }
    let mut ids = checks.to_vec();
    ids.push(PARSE_FAILURE);
    sarif_answered(stdout, &ids)
}
