use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn ast_grep_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let config = rule.params.get("resolve").and_then(|v| v.as_str())
        .map(|name| at.folder.join(name)).filter(|path| regular_text(path, at.fs).is_some());
    super::nearest_sgconfig(at.folder, at.fs).into_iter().chain(config).collect()
}
