use crate::config_there::config_there;
use crate::joined_unless_rooted::joined_unless_rooted;
use crate::var_names::CARGO_HOME;
use crate::HOME_VAR;
use std::path::{Path, PathBuf};

pub(crate) fn cargo_config_paths<'a>(
    cwd: &'a Path,
    env: &dyn Fn(&str) -> Option<String>,
    files: &'a dyn ports::Files,
) -> impl Iterator<Item = PathBuf> + 'a {
    let home = env(CARGO_HOME).filter(|dir| !dir.is_empty()).map(|dir| joined_unless_rooted(cwd, &dir))
        .or_else(|| env(HOME_VAR).map(|dir| joined_unless_rooted(cwd, &dir).join(".cargo")));
    cwd.ancestors().map(|dir| dir.join(".cargo")).chain(home).filter_map(move |dir| {
        ["config", "config.toml"].map(|name| dir.join(name)).into_iter().find(|path| config_there(path, files))
    })
}
