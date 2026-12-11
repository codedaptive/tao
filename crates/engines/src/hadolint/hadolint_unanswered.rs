use crate::sarif::sarif_unanswered;

pub(crate) fn hadolint_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let mut ids = checks.to_vec();
    ids.push("DL1000");
    sarif_unanswered(stdout, &ids)
}
