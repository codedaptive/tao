use super::{path_from, RUFF};
use crate::entry::narrow_cmd;
use ports::Cmd;
use rules::RelPath;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

pub(crate) fn ruff_targets(cmd: Cmd, folder: &Path, only: &[RelPath], cwd: &Path, files: &dyn ports::Files) -> Cmd {
    let first = cmd.args.len().saturating_sub(1);
    let mut cmd = narrow_cmd(&RUFF, cmd, folder, only, files);
    if cwd != folder {
        let base: PathBuf = std::iter::once(Component::CurDir)
            .chain(path_from(cwd, folder).components())
            .collect();
        for arg in cmd.args.iter_mut().skip(first).filter(|arg| *arg != "--force-exclude") {
            *arg = OsString::from(if arg == "." { base.clone() } else { base.join(&*arg) });
        }
    }
    cmd.cwd = Some(cwd.to_path_buf());
    cmd
}
