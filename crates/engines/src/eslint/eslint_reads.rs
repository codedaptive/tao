use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const CONFIG_NAMES: [&str; 6] = [
    "eslint.config.js", "eslint.config.mjs", "eslint.config.cjs",
    "eslint.config.ts", "eslint.config.mts", "eslint.config.cts",
];

pub(crate) fn eslint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let exists = |path: &PathBuf| regular_text(path, at.fs).is_some();
    let mut reads = BTreeSet::new();
    reads.extend(Some(at.folder.join("eslint-suppressions.json")).filter(exists));
    if let Some(config) = &rule.config {
        reads.extend(Some(at.folder.join(config)).filter(exists));
    } else {
        let dirs: BTreeSet<_> = at.files.iter().filter_map(|file| Path::new(file.as_str()).parent()).collect();
        for dir in dirs {
            reads.extend(at.folder.join(dir).ancestors().find_map(|ancestor| {
                CONFIG_NAMES.iter().map(|name| ancestor.join(name)).find(exists)
            }));
        }
    }
    reads.into_iter().collect()
}
