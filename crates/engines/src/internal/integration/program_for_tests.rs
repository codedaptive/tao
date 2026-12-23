// codechi:test zit
//! Zone integration test for program_for.rs: ESLint's executable local `node_modules/.bin/eslint` in a real temporary
//! folder, else the entry's program.

use crate::entry::Entry;
use crate::eslint::ESLINT;
use crate::program_for::program_for;
use crate::stylelint::STYLELINT;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

/// A program's `.bin` file name: npm's `<name>.cmd` on Windows, where PATHEXT names what runs.
fn bin(name: &str) -> String {
    if cfg!(windows) { format!("{name}.cmd") } else { name.to_string() }
}

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-program-for-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

/// A file at `path` with `mode` (on Unix; Windows has no file mode bits, and any regular file there is a program).
fn write_program(path: &Path, mode: u32) {
    fs::write(path, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }
    #[cfg(windows)]
    let _ = mode;
}

#[test]
fn program_for_prefers_a_local_eslint() {
    // (row, entry, `.bin` name, symlink flag and file mode if made, whether the folder is given, the program
    // expected, which is under the folder when the last column is true)
    let local = format!("node_modules/.bin/{}", bin("eslint"));
    let cases: [(&str, &Entry, Option<(String, bool, u32)>, bool, &str, bool); 4] = [
        ("eslint local file", &ESLINT, Some((bin("eslint"), false, 0o755)), true, &local, true),
        ("eslint no local file", &ESLINT, None, true, "eslint", false),
        ("eslint no folder", &ESLINT, Some((bin("eslint"), false, 0o755)), false, "eslint", false),
        ("stylelint local file", &STYLELINT, Some((bin("stylelint"), false, 0o755)), true, "stylelint", false),
    ];
    // Unix only: Windows makes a symlink only with a privilege, and has no execute bit to leave off.
    let unix_only: Vec<(&str, &Entry, Option<(String, bool, u32)>, bool, &str, bool)> = if cfg!(unix) {
        vec![
            ("eslint local symlink", &ESLINT, Some((bin("eslint"), true, 0o755)), true, &local, true),
            ("eslint local not executable", &ESLINT, Some((bin("eslint"), false, 0o644)), true, "eslint", false),
        ]
    } else {
        Vec::new()
    };
    for (row, entry, made, give_folder, expected, under_folder) in cases.into_iter().chain(unix_only) {
        let folder = TempFolder::new(&row.replace(' ', "-"));
        let root = &folder.0;
        if let Some((name, linked, mode)) = made {
            fs::create_dir_all(root.join("node_modules/.bin")).unwrap();
            let bin = root.join("node_modules/.bin").join(name);
            if linked {
                write_program(&root.join("node_modules/real-bin"), mode);
                // Unix only: Windows makes a symlink only with a privilege, so no row there asks for a link.
                #[cfg(unix)]
                std::os::unix::fs::symlink(root.join("node_modules/real-bin"), &bin).unwrap();
            } else {
                write_program(&bin, mode);
            }
        }
        let got = program_for(entry, give_folder.then_some(root.as_path()), crate::disk_ports::disk_ports());
        let want = if under_folder { root.join(expected).into_os_string() } else { OsString::from(expected) };
        assert!(same_program(&got, &want), "{row}: {got:?} is not {want:?}");
    }
}

/// `got` names `want`. Windows file names ignore letter case, and the found name takes its extension as PATHEXT
/// writes it (`.CMD`), so there the two are compared without case.
fn same_program(got: &OsStr, want: &OsStr) -> bool {
    if cfg!(windows) { got.eq_ignore_ascii_case(want) } else { got == want }
}
