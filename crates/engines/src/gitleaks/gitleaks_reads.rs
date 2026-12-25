use super::{config_text, extend_chain, ignore_text, GITLEAKS_IGNORE};
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn gitleaks_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let ignore = at.folder.join(GITLEAKS_IGNORE);
    Ok(extend_chain(at.folder, rule.config.as_deref(), &|p: &Path| config_text(p, at.fs))
        .map(|(path, _)| path)
        .chain(ignore_text(&ignore, at.fs).transpose().map(|_| ignore))
        .collect())
}
