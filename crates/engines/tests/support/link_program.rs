//! `link_program`: puts a found program into a test's own bin folder under its own file name.

use std::path::Path;

/// Makes `program` (a full path, as `procio::which` gives it) runnable from folder `dir` under its file name: on unix a
/// symlink to it; on Windows, where a symlink needs privilege, a hard link, or a copy when `dir` is on another volume.
/// The program must run from any folder: on Windows a launcher that finds its files next to itself does not (git's
/// does not; `git_only_path` handles git).
pub fn link_program(program: &Path, dir: &Path) {
    let link = dir.join(program.file_name().unwrap());
    #[cfg(unix)]
    std::os::unix::fs::symlink(program, link).unwrap();
    #[cfg(windows)]
    if std::fs::hard_link(program, &link).is_err() {
        std::fs::copy(program, link).unwrap();
    }
}
