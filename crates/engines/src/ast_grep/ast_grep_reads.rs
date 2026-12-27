use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn ast_grep_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let config = rule.params.get("resolve").and_then(|v| v.as_str())
        .map(|name| crate::joined_unless_rooted::joined_unless_rooted(at.folder, name));
    held_reads(super::nearest_sgconfig(at.folder, at.fs).into_iter().chain(config), at.fs)
}
