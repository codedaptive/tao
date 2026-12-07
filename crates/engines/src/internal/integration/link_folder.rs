//! `link_folder`: a link to a folder for the zone integration tests that need one.

use std::path::Path;

/// Makes `link` lead to the folder `target` (absolute): a symlink on Unix; on Windows a junction, made by `mklink /J`,
/// which needs no privilege where a symlink does and is a reparse point as a symlink is. `mklink` takes plain disk
/// paths, so a verbatim `\\?\X:\` path loses its `\\?\` first; any other path (`\\?\UNC\...` too) goes as given.
pub(crate) fn link_folder(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        use crate::strip_verbatim_disk::strip_verbatim_disk;
        let args = ["/c", "mklink", "/J"].map(std::ffi::OsString::from).into_iter();
        let paths = [link, target].map(|path| strip_verbatim_disk(path).into_os_string());
        let made = procio::run(&procio::Cmd { args: args.chain(paths).collect(), ..procio::Cmd::new("cmd") }).unwrap();
        assert_eq!(made.code, Some(0), "mklink /J: {}", String::from_utf8_lossy(&made.stderr));
    }
}
