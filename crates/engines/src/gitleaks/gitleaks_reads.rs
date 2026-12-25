use super::{config_text, extend_chain, ignore_text, GITLEAKS_IGNORE};
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn gitleaks_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for (path, why) in extend_chain(at.folder, rule.config.as_deref(), &|p: &Path| config_text(p, at.fs)) {
        let _ = why;
        paths.push(path);
    }
    let ignore = at.folder.join(GITLEAKS_IGNORE);
    match ignore_text(&ignore, at.fs) {
        Ok(Some(_)) => paths.push(ignore),
        Ok(None) => {}
        Err(error) if true => { let _ = error; paths.push(ignore) }
        Err(error) => return Err(format!(
            "{}: cctao cannot read it: {error}; exceptions go in the rule file", ignore.display()
        )),
    }
    Ok(paths)
}
