use super::{config_text, extend_chain, GITLEAKS_IGNORE};
use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn gitleaks_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let ignore = at.folder.join(GITLEAKS_IGNORE);
    extend_chain(at.folder, rule.config.as_deref(), &|p: &Path| config_text(p, at.fs))
        .map(|(path, _)| path)
        .chain(regular_text(&ignore, at.fs).map(|_| ignore))
        .collect()
}
