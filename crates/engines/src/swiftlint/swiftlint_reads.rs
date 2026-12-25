use crate::config_missing::config_missing;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn swiftlint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    if rule.config.is_some() {
        return Ok(Vec::new());
    }
    let present = |path: &Path| !at.fs.read_bytes(path).is_err_and(|err| config_missing(&err));
    let mut paths = BTreeSet::new();
    let own = at.folder.join(".swiftlint.yml");
    if present(&own) {
        paths.insert(own);
    }
    if rule.params.is_empty() {
        let dirs: BTreeSet<_> = at.files.iter().filter_map(|file| {
            at.folder.join(file.as_str()).parent().map(PathBuf::from)
        }).collect();
        for dir in dirs {
            paths.extend(dir.ancestors().take_while(|dir| *dir != at.folder)
                .map(|dir| dir.join(".swiftlint.yml")).filter(|path| present(path)));
        }
    }
    Ok(paths.into_iter().collect())
}
