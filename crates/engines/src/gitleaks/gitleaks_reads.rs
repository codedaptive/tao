use super::{config_text, extend_chain, ignore_text, GITLEAKS_IGNORE};
use crate::reads_at::ReadsAt;
use crate::unreadable_why::unreadable_why;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn gitleaks_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for (path, why) in extend_chain(at.folder, rule.config.as_deref(), &|p: &Path| config_text(p, at.fs)) {
        if let Some(why) = why {
            return Err(why);
        }
        paths.push(path);
    }
    let ignore = at.folder.join(GITLEAKS_IGNORE);
    match ignore_text(&ignore, at.fs) {
        Ok(Some(_)) => paths.push(ignore),
        Ok(None) => {}
        Err(error) => return Err(unreadable_why(&ignore, &error)),
    }
    Ok(paths)
}
