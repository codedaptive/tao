//! `folder_link`: a link to a folder, for the tests that check a link on the path is refused. On Windows it is a
//! junction: a symbolic link needs admin rights or developer mode there, and a junction needs neither. std treats a
//! junction as a link (`symlink_metadata` says `is_symlink`), and `remove_dir_all` does not follow it.

use std::path::Path;

/// Makes `link` a link to the folder `target`.
#[cfg(unix)]
pub(super) fn folder_link(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

/// Makes `link` a junction to the folder `target`, with `cmd /C mklink /J`. Both paths are rebuilt from their
/// components, so each separator is a backslash: mklink can refuse forward slashes.
#[cfg(windows)]
pub(super) fn folder_link(target: &Path, link: &Path) {
    use std::path::PathBuf;
    let native = |path: &Path| path.components().collect::<PathBuf>().into_os_string();
    let args = vec!["/C".into(), "mklink".into(), "/J".into(), native(link), native(target)];
    let made = procio::run(&procio::Cmd { args, ..procio::Cmd::new("cmd") }).unwrap();
    assert_eq!(made.code, Some(0), "mklink /J: {}", String::from_utf8_lossy(&made.stderr));
}
