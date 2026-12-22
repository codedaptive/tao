use crate::entry::{entry_cmd, Entry};
use procio::Cmd;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

const REMOVED: [&str; 3] = ["XDG_CONFIG_HOME", "PYTHONPATH", "PYTHONUSERBASE"];

const HOMES: &[&str] = if cfg!(windows) { &["HOME", "USERPROFILE"] } else { &["HOME"] };

pub(crate) fn sqlfluff_cmd(
    entry: &Entry,
    check: &str,
    config: Option<&str>,
    files: &[PathBuf],
    cwd: &Path,
    home: &Path,
    ports: crate::EnginePorts<'_>,
) -> Cmd {
    let mut cmd = entry_cmd(entry, OsStr::new(check), &[], config, cwd, ports);
    cmd.args.push("--".into());
    cmd.args.extend(files.iter().map(|file| file.clone().into_os_string()));
    cmd.env.extend(HOMES.iter().map(|name| (name.into(), home.into())));
    cmd.env_remove.extend(REMOVED.map(OsString::from));
    cmd
}
