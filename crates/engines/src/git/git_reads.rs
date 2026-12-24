use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use crate::var_names::{GIT_CONFIG_GLOBAL, GIT_CONFIG_NOSYSTEM, GIT_CONFIG_SYSTEM, XDG_CONFIG_HOME};
use crate::HOME_VAR;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn git_reads(_rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if !matches!((at.env)(GIT_CONFIG_NOSYSTEM).as_deref(), Some("1" | "true" | "yes" | "on")) {
        paths.push(at.folder.join((at.env)(GIT_CONFIG_SYSTEM).unwrap_or_else(|| "/etc/gitconfig".into())));
    }
    if let Some(file) = (at.env)(GIT_CONFIG_GLOBAL) {
        paths.push(at.folder.join(file));
    } else {
        let home = (at.env)(HOME_VAR).map(|dir| at.folder.join(dir));
        let xdg = (at.env)(XDG_CONFIG_HOME).filter(|s| !s.is_empty()).map(|dir| at.folder.join(dir))
            .or_else(|| home.as_ref().map(|dir| dir.join(".config")));
        paths.extend(xdg.map(|dir| dir.join("git/config")));
        paths.extend(home.map(|dir| dir.join(".gitconfig")));
    }
    let git = at.top.join(".git");
    let dir = regular_text(&git, at.fs).and_then(|text| text.trim().strip_prefix("gitdir: ").map(|dir| at.top.join(dir)))
        .unwrap_or(git);
    let common = regular_text(&dir.join("commondir"), at.fs).map(|text| dir.join(text.trim())).unwrap_or_else(|| dir.clone());
    paths.push(common.join("config"));
    paths.retain(|path| regular_text(path, at.fs).is_some());
    paths
}
