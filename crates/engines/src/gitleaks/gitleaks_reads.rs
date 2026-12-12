use super::extend_chain;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn gitleaks_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let ignore = at.folder.join(".gitleaksignore");
    extend_chain(at.folder, rule.config.as_deref(), at.read)
        .map(|(path, _)| path)
        .chain((at.read)(&ignore).map(|_| ignore))
        .collect()
}
