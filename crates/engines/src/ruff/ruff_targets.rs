//! `ruff_targets`: a ruff check run's targets, narrowed and placed for the folder ruff runs in.

use super::RUFF;
use crate::entry::narrow_cmd;
use procio::Cmd;
use rules::RelPath;
use std::ffi::OsString;
use std::path::Path;

/// `cmd`, a ruff check run built in `folder` (the rule file's canonical folder) whose arguments end in `.`, narrowed to
/// `only` as `narrow_cmd` narrows RUFF's runs, then run in `cwd`. When `cwd` is not `folder` (a settings file in
/// another folder, whose relative paths ruff resolves from the folder it runs in, proof r1-r4), each target operand
/// (every argument from where `.` was, other than `--force-exclude`) becomes `folder` joined to it, `.` becoming
/// `folder` itself: an absolute target from the settings file's folder checks what `.` checks in `folder` (proof r2).
pub(crate) fn ruff_targets(cmd: Cmd, folder: &Path, only: &[RelPath], cwd: &Path) -> Cmd {
    let first = cmd.args.len().saturating_sub(1);
    let mut cmd = narrow_cmd(&RUFF, cmd, folder, only);
    if cwd != folder {
        for arg in cmd.args.iter_mut().skip(first).filter(|arg| *arg != "--force-exclude") {
            *arg = OsString::from(if arg == "." { folder.to_path_buf() } else { folder.join(&*arg) });
        }
    }
    cmd.cwd = Some(cwd.to_path_buf());
    cmd
}
