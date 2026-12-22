use super::RUFF;
use crate::entry::narrow_cmd;
use ports::Cmd;
use rules::RelPath;
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn ruff_targets(cmd: Cmd, folder: &Path, only: &[RelPath], cwd: &Path, files: &dyn ports::Files) -> Cmd {
    let first = cmd.args.len().saturating_sub(1);
    let mut cmd = narrow_cmd(&RUFF, cmd, folder, only, files);
    if cwd != folder {
        for arg in cmd.args.iter_mut().skip(first).filter(|arg| *arg != "--force-exclude") {
            *arg = OsString::from(if arg == "." { folder.to_path_buf() } else { folder.join(&*arg) });
        }
    }
    cmd.cwd = Some(cwd.to_path_buf());
    cmd
}
