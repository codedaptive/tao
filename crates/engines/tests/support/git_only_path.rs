//! `git_only_path`: a PATH value under which git is found and no engine is.

use std::ffi::OsString;
use std::path::Path;

/// Makes git findable from folder `bin` (which exists) and returns the PATH value to set: on unix `bin` alone, holding
/// a symlink to the git found on this process's PATH. On Windows a symlink needs privilege and a git.exe launcher
/// moved out of its install cannot find the rest of git, so `bin` comes first, then git's exec path (`git
/// --exec-path`), the install's own folder that holds git.exe and git's helper programs only.
pub fn git_only_path(bin: &Path) -> OsString {
    let git = procio::which("git").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(std::fs::canonicalize(git).unwrap(), bin.join("git")).unwrap();
        bin.as_os_str().to_owned()
    }
    #[cfg(windows)]
    {
        let out = procio::run(&procio::Cmd { args: vec!["--exec-path".into()], ..procio::Cmd::new(git) }).unwrap();
        assert_eq!(out.code, Some(0), "git --exec-path: {}", String::from_utf8_lossy(&out.stderr));
        let exec_path = String::from_utf8(out.stdout).unwrap();
        std::env::join_paths([bin, Path::new(exec_path.trim())]).unwrap()
    }
}
