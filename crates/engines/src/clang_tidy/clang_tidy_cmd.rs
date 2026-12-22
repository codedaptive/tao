use crate::entry::{entry_cmd, Entry};
use procio::Cmd;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn clang_tidy_cmd(entry: &Entry, check: &str, config: Option<&str>, files: &[PathBuf], cwd: &Path, ports: crate::EnginePorts<'_>) -> Cmd {
    let mut cmd = entry_cmd(entry, OsStr::new(check), &[], config, cwd, ports);
    if config.is_none() {
        cmd.args.push("--config={}".into());
    }
    cmd.args.extend(files.iter().map(|file| cwd.join(file).into_os_string()));
    cmd
}
