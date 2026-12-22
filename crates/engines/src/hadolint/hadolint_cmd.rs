use crate::entry::{entry_cmd, Entry};
use procio::Cmd;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn hadolint_cmd(
    entry: &Entry,
    check: &str,
    config: &Path,
    files: &[PathBuf],
    cwd: &Path,
    removed: &[OsString],
    ports: crate::EnginePorts<'_>,
) -> Cmd {
    let mut cmd = entry_cmd(entry, OsStr::new(check), &[], None, cwd, ports);
    let mut config_arg = OsString::from("--config=");
    config_arg.push(config);
    cmd.args.extend([config_arg, OsString::from("--")]);
    cmd.args.extend(files.iter().map(|file| file.clone().into_os_string()));
    cmd.env_remove.extend_from_slice(removed);
    cmd
}
