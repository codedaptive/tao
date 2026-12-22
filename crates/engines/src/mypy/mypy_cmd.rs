use crate::entry::{entry_cmd, Entry};
use procio::Cmd;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn mypy_cmd(entry: &Entry, check: &str, config: Option<&Path>, files: &[PathBuf], cwd: &Path, ports: crate::EnginePorts<'_>) -> Cmd {
    let mut cmd = entry_cmd(entry, OsStr::new(check), &[], None, cwd, ports);
    let mut config_arg = OsString::from("--config-file=");
    if let Some(config) = config {
        config_arg.push(config);
    }
    cmd.args.push(config_arg);
    cmd.args.push("--".into());
    cmd.args.extend(files.iter().map(|file| file.clone().into_os_string()));
    cmd
}
