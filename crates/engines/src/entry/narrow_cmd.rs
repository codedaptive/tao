//! `narrow_cmd`: an entry's check run narrowed to the paths a check is given.

use super::{narrow_paths, Entry, Narrow};
use crate::operand::operand;
use procio::Cmd;
use rules::RelPath;
use std::ffi::{OsStr, OsString};
use std::path::Path;

/// `cmd`, `entry`'s check run in `folder`, narrowed to `only` (relative to `folder`). For `Narrow::Paths { whole,
/// flags }` with `narrow_paths` giving at least one path: the trailing arguments `whole` are dropped, then `flags`
/// and each path `narrow_paths` gives (for ruff, the folders holding the files), as one operand (`operand`: `./<path>`
/// for a relative path, `.` as it is, so a name starting with `-` is never read as an option), are pushed. `whole`
/// must be the command's last arguments; when they are not, the command is not one this entry built, so it is
/// returned unchanged rather than given paths beside the whole folder.
/// For `Narrow::Cannot` and `Narrow::Flow`, an empty `only`, or no path the engine is given: `cmd` unchanged.
pub(crate) fn narrow_cmd(entry: &Entry, mut cmd: Cmd, folder: &Path, only: &[RelPath]) -> Cmd {
    let Narrow::Paths { whole, flags } = entry.narrow else { return cmd };
    if only.is_empty() {
        return cmd;
    }
    let paths = narrow_paths(entry.engine, folder, only);
    let Some(kept) = cmd.args.len().checked_sub(whole.len()) else { return cmd };
    if paths.is_empty() || cmd.args[kept..].iter().map(OsString::as_os_str).ne(whole.iter().map(OsStr::new)) {
        return cmd;
    }
    cmd.args.truncate(kept);
    cmd.args.extend(flags.iter().map(OsString::from));
    cmd.args.extend(paths.iter().map(|path| operand(Path::new(path.as_str()))));
    cmd
}
