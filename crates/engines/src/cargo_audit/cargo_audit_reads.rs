use crate::reads_at::ReadsAt;
use crate::HOME_VAR;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn cargo_audit_reads(_rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let home = (at.env)("CARGO_HOME").filter(|dir| !dir.is_empty()).map(|dir| at.folder.join(dir))
        .or_else(|| (at.env)(HOME_VAR).map(|dir| at.folder.join(dir).join(".cargo")));
    std::iter::once(at.folder.join(".cargo")).chain(home)
        .map(|dir| dir.join("audit.toml"))
        .find(|path| (at.read)(path).is_some())
        .into_iter().collect()
}
