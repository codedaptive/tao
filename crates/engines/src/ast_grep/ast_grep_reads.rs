use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn ast_grep_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let config = rule.params.get("resolve").and_then(|v| v.as_str())
        .map(|name| at.folder.join(name)).filter(|path| regular_text(path, at.fs).is_some());
    at.folder.ancestors()
        .flat_map(|dir| [dir.join("sgconfig.yml"), dir.join("sgconfig.yaml")])
        .find(|path| regular_text(path, at.fs).is_some())
        .into_iter().chain(config).collect()
}
