use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn ast_grep_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let config = rule.params.get("resolve").and_then(|v| v.as_str())
        .map(|name| at.folder.join(name)).filter(|path| (at.read)(path).is_some());
    at.folder.ancestors()
        .flat_map(|dir| [dir.join("sgconfig.yml"), dir.join("sgconfig.yaml")])
        .find(|path| (at.read)(path).is_some())
        .into_iter().chain(config).collect()
}
