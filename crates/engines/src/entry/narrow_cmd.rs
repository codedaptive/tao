use super::{narrow_paths, Entry, Narrow};
use crate::operand::operand;
use ports::Cmd;
use rules::RelPath;
use std::ffi::{OsStr, OsString};
use std::path::Path;

pub(crate) fn narrow_cmd(entry: &Entry, mut cmd: Cmd, folder: &Path, only: &[RelPath], files: &dyn ports::Files) -> Cmd {
    let Narrow::Paths { whole, flags } = entry.narrow else { return cmd };
    if only.is_empty() {
        return cmd;
    }
    let paths = narrow_paths(entry.engine, folder, only, files);
    let Some(kept) = cmd.args.len().checked_sub(whole.len()) else { return cmd };
    if paths.is_empty() || cmd.args[kept..].iter().map(OsString::as_os_str).ne(whole.iter().map(OsStr::new)) {
        return cmd;
    }
    cmd.args.truncate(kept);
    cmd.args.extend(flags.iter().map(OsString::from));
    cmd.args.extend(paths.iter().map(|path| operand(Path::new(path.as_str()))));
    cmd
}
