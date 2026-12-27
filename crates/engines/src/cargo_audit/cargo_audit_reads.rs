use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use crate::var_names::CARGO_HOME;
use crate::HOME_VAR;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn cargo_audit_reads(_rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let home = (at.env)(CARGO_HOME).filter(|dir| !dir.is_empty()).map(|dir| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &dir))
        .or_else(|| (at.env)(HOME_VAR).map(|dir| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &dir).join(".cargo")));
    held_reads(std::iter::once(at.folder.join(".cargo")).chain(home)
        .map(|dir| dir.join("audit.toml"))
        .find(|path| config_there(path, at.fs)), at.fs)
}
