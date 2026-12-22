use crate::entry::{entry_cmd, Entry};
use procio::Cmd;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(crate) fn ripgrep_cmd(entry: &Entry, check: &str, ignore_case: bool, files: &[PathBuf], folder: &Path, ports: crate::EnginePorts<'_>) -> Cmd {
    let mut cmd = entry_cmd(entry, OsStr::new(check), &[], None, folder, ports);
    if ignore_case {
        cmd.args.push("-i".into());
    }
    cmd.args.extend(["-e", check, "--"].map(OsString::from));
    cmd.args.extend(files.iter().map(|file| file.as_os_str().to_owned()));
    cmd
}
