// codechi:test zit
#![cfg(windows)]
//! Windows checks of the shared test helpers in `support/`: what `git_only_path` takes from `git --exec-path`, and
//! that `fake_program`'s batch file prints its lines as given. Both are about how Windows and cmd.exe behave, so off
//! Windows this target is empty.

use std::fs;
use std::path::{Path, PathBuf};

#[path = "support/fake_program.rs"]
mod fake_program;
#[path = "support/git_only_path.rs"]
mod git_only_path;

/// A fresh folder under the temp folder, unique to this process and test; removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("engines-zitw-{}-support-{test}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn git_only_path_puts_the_folder_holding_git_exe_second() {
    let scratch = Scratch::new("git-only-path");
    let git = procio::which("git").unwrap();
    let out = procio::run(
        &procio::Cmd { args: vec!["--exec-path".into()], ..procio::Cmd::new(git) },
        &host::SystemClock::default(),
    ).unwrap();
    assert_eq!(out.code, Some(0), "git --exec-path: {}", String::from_utf8_lossy(&out.stderr));
    let exec_path = String::from_utf8(out.stdout).unwrap();
    let exec_path = Path::new(exec_path.trim());
    assert!(exec_path.join("git.exe").is_file(), "no git.exe in {}", exec_path.display());
    let path = git_only_path::git_only_path(&scratch.0);
    assert_eq!(std::env::split_paths(&path).collect::<Vec<_>>(), vec![scratch.0.clone(), exec_path.to_path_buf()]);
}

#[test]
fn fake_program_prints_each_line_as_given() {
    let scratch = Scratch::new("fake-program");
    let lines = ["a^b", "x & y | z < w > v (u)", "\"a^b & c\"", "say \"x & y\" then & z", "100%"];
    fake_program::fake_program(&scratch.0, "fake", &lines, 3);
    let out = procio::run(&procio::Cmd::new(scratch.0.join("fake.cmd")), &host::SystemClock::default()).unwrap();
    assert_eq!(
        (out.code, String::from_utf8(out.stdout).unwrap()),
        (Some(3), "a^b\r\nx & y | z < w > v (u)\r\n\"a^b & c\"\r\nsay \"x & y\" then & z\r\n100%\r\n".to_string())
    );
}
