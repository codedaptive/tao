use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(crate) fn swiftlint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    if rule.config.is_some() {
        return Vec::new();
    }
    let mut paths = BTreeSet::new();
    let own = at.folder.join(".swiftlint.yml");
    if regular_text(&own, at.fs).is_some() {
        paths.insert(own);
    }
    if rule.params.is_empty() {
        let dirs: BTreeSet<_> = at.files.iter().filter_map(|file| {
            at.folder.join(file.as_str()).parent().map(PathBuf::from)
        }).collect();
        for dir in dirs {
            paths.extend(dir.ancestors().take_while(|dir| *dir != at.folder)
                .map(|dir| dir.join(".swiftlint.yml")).filter(|path| regular_text(path, at.fs).is_some()));
        }
    }
    paths.into_iter().collect()
}
