use crate::held_or_why::held_or_why;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use crate::var_names::{GIT_CONFIG_GLOBAL, GIT_CONFIG_NOSYSTEM, GIT_CONFIG_SYSTEM, XDG_CONFIG_HOME};
use crate::HOME_VAR;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn git_reads(_rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    if !matches!((at.env)(GIT_CONFIG_NOSYSTEM).as_deref(), Some("1" | "true" | "yes" | "on")) {
        paths.push(crate::joined_unless_rooted::joined_unless_rooted(at.folder, (at.env)(GIT_CONFIG_SYSTEM).as_deref().unwrap_or("/etc/gitconfig")));
    }
    if let Some(file) = (at.env)(GIT_CONFIG_GLOBAL) {
        paths.push(crate::joined_unless_rooted::joined_unless_rooted(at.folder, &file));
    } else {
        let home = (at.env)(HOME_VAR).map(|dir| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &dir));
        let xdg = (at.env)(XDG_CONFIG_HOME).filter(|s| !s.is_empty()).map(|dir| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &dir))
            .or_else(|| home.as_ref().map(|dir| dir.join(".config")));
        paths.extend(xdg.map(|dir| dir.join("git").join("config")));
        paths.extend(home.map(|dir| dir.join(".gitconfig")));
    }
    let git = at.top.join(".git");
    let dir = held_or_why(&git, at.fs)?
        .and_then(|text| text.trim().strip_prefix("gitdir: ").map(|dir| crate::joined_unless_rooted::joined_unless_rooted(at.top, dir)))
        .unwrap_or(git);
    let common = held_or_why(&dir.join("commondir"), at.fs)?.map_or_else(|| dir.clone(), |text| crate::joined_unless_rooted::joined_unless_rooted(&dir, text.trim()));
    paths.push(common.join("config"));
    held_reads(paths, at.fs)
}
