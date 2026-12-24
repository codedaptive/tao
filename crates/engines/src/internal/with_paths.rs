use ports::Cmd;
use std::ffi::OsString;

pub(crate) fn with_paths(cmd: &Cmd, batch: &[OsString]) -> Cmd {
    let mut cmd = cmd.clone();
    cmd.args.extend_from_slice(batch);
    cmd
}
