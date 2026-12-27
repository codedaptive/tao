use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const CONFIG_NAMES: [&str; 6] = [
    "eslint.config.js", "eslint.config.mjs", "eslint.config.cjs",
    "eslint.config.ts", "eslint.config.mts", "eslint.config.cts",
];

pub(crate) fn eslint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let mut reads = BTreeSet::from([at.folder.join("eslint-suppressions.json")]);
    if let Some(config) = &rule.config {
        reads.insert(crate::joined_unless_rooted::joined_unless_rooted(at.folder, config));
    } else {
        let dirs: BTreeSet<_> = at.files.iter().filter_map(|file| Path::new(file.as_str()).parent()).collect();
        for dir in dirs {
            reads.extend(program_path::joined_parts(at.folder, &dir.to_string_lossy()).ancestors().find_map(|ancestor| {
                CONFIG_NAMES.iter().map(|name| ancestor.join(name)).find(|path| config_there(path, at.fs))
            }));
        }
    }
    held_reads(reads, at.fs)
}
