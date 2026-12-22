use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use crate::HOME_VAR;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn golangci_lint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    if rule.config.is_some() {
        return Vec::new();
    }
    let home = (at.env)(HOME_VAR).map(|dir| at.folder.join(dir));
    at.folder.ancestors().chain(home.as_deref())
        .flat_map(|dir| ["json", "toml", "yaml", "yml"].map(|ext| dir.join(format!(".golangci.{ext}"))))
        .find(|path| regular_text(path, at.fs).is_some())
        .into_iter().collect()
}
