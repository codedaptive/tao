//! `link_folder`: a link to a folder for the zone integration tests that need one.

use std::path::Path;

pub(crate) fn link_folder(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        use program_path::strip_verbatim_disk;
        let args = ["/c", "mklink", "/J"].map(std::ffi::OsString::from).into_iter();
        let paths = [link, target].map(|path| strip_verbatim_disk(path).into_os_string());
        let made = procio::run(
            &procio::Cmd { args: args.chain(paths).collect(), ..procio::Cmd::new("cmd") },
            &host::SystemClock::default(),
        ).unwrap();
        assert_eq!(made.code, Some(0), "mklink /J: {}", String::from_utf8_lossy(&made.stderr));
    }
}
