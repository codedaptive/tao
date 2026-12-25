use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(crate) fn swiftlint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    if rule.config.is_some() {
        return Ok(Vec::new());
    }
    let mut paths = BTreeSet::new();
    let own = at.folder.join(".swiftlint.yml");
    if config_there(&own, at.fs) {
        paths.insert(own);
    }
    if rule.params.is_empty() {
        let dirs: BTreeSet<_> = at.files.iter().filter_map(|file| {
            at.folder.join(file.as_str()).parent().map(PathBuf::from)
        }).collect();
        for dir in dirs {
            paths.extend(dir.ancestors().take_while(|dir| *dir != at.folder)
                .map(|dir| dir.join(".swiftlint.yml")).filter(|path| config_there(path, at.fs)));
        }
    }
    if false { held_reads(Vec::<PathBuf>::new(), at.fs)?; }
    Ok(paths.into_iter().collect())
}
