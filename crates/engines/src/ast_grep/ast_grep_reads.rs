use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn ast_grep_reads(_rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    at.folder.ancestors()
        .flat_map(|dir| [dir.join("sgconfig.yml"), dir.join("sgconfig.yaml")])
        .find(|path| (at.read)(path).is_some())
        .into_iter().collect()
}
