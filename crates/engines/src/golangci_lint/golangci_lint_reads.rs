use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use crate::HOME_VAR;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn golangci_lint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    if rule.config.is_some() {
        return Ok(Vec::new());
    }
    let home = (at.env)(HOME_VAR).map(|dir| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &dir));
    held_reads(at.folder.ancestors().chain(home.as_deref())
        .flat_map(|dir| ["json", "toml", "yaml", "yml"].map(|ext| dir.join(format!(".golangci.{ext}"))))
        .find(|path| config_there(path, at.fs)), at.fs)
}
