use crate::engine_reads::engine_reads;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use crate::rel_to_folder::rel_to_folder;
use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) fn rule_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<RelPath>, String> {
    let config = held_reads(
        rule.config.iter().map(|name| crate::joined_unless_rooted::joined_unless_rooted(at.folder, name)),
        at.fs,
    )?;
    let mut reads: Vec<_> = config.into_iter().chain(engine_reads(rule, at)?)
        .filter_map(|path| {
            let raw = path.to_string_lossy();
            rel_to_folder(at.folder, at.folder, &raw)
                .or_else(|| rel_to_folder(at.folder, Path::new(""), &raw))
        })
        .filter(|path| !at.files.contains(path))
        .collect();
    reads.sort();
    reads.dedup();
    Ok(reads)
}
