// codechi:test zut
//! `which_in` on files the tests make. The exec-bit tests and rows, and the relative-entry test, run on unix only;
//! `which_in_pathext_cases` runs on Windows only and needs this process's PATHEXT to list .EXE and .CMD (the Windows
//! default); the rest run on both.

use std::ffi::{OsStr, OsString};
use std::fs;
// Windows has no exec bit in a file's mode; only the unix mode helpers use this.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::which::which_in;

/// The program file the shared tests look up. On Windows it ends in a PATHEXT extension, so it is tried as given.
#[cfg(unix)]
const TOOL: &str = "tool";
#[cfg(windows)]
const TOOL: &str = "tool.exe";

/// Two fresh dirs under the temp dir, unique to this process and test; `cleanup` removes them.
fn dirs(test: &str) -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("procio-zut-which-{}-{test}", std::process::id()));
    let (a, b) = (root.join("a"), root.join("b"));
    fs::create_dir_all(&a).unwrap();
    fs::create_dir_all(&b).unwrap();
    (a, b)
}

fn cleanup(a: &Path) {
    fs::remove_dir_all(a.parent().unwrap()).unwrap();
}

/// An empty file `which` may return: on unix it needs an execute bit, so it gets mode 0o755.
#[cfg(unix)]
fn file(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, b"").unwrap();
    set_mode(path, 0o755)
}

/// An empty file `which` may return: on Windows any regular file is one.
#[cfg(windows)]
fn file(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, b"").unwrap();
    path
}

// Windows has no exec bit in a file's mode.
#[cfg(unix)]
fn set_mode(path: PathBuf, mode: u32) -> PathBuf {
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    path
}

fn path_var(dirs: &[&Path]) -> OsString {
    std::env::join_paths(dirs).unwrap()
}

#[test]
fn first_dir_on_path_wins() {
    let (a, b) = dirs("first_wins");
    let in_a = file(&a, TOOL);
    file(&b, TOOL);
    let found = which_in(OsStr::new(TOOL), Some(&path_var(&[&a, &b])));
    cleanup(&a);
    assert_eq!(found, Some(in_a));
}

// Windows has no exec bit in a file's mode.
#[cfg(unix)]
#[test]
fn a_non_executable_file_is_skipped() {
    let (a, b) = dirs("non_exec_skipped");
    set_mode(file(&a, TOOL), 0o644);
    let in_b = set_mode(file(&b, TOOL), 0o700);
    let found = which_in(OsStr::new(TOOL), Some(&path_var(&[&a, &b])));
    cleanup(&a);
    assert_eq!(found, Some(in_b));
}

// Windows has no exec bit in a file's mode.
#[cfg(unix)]
#[test]
fn only_non_executable_files_give_none() {
    let (a, b) = dirs("only_non_exec");
    set_mode(file(&a, TOOL), 0o644);
    let found = which_in(OsStr::new(TOOL), Some(&path_var(&[&a, &b])));
    cleanup(&a);
    assert_eq!(found, None);
}

#[test]
fn a_directory_with_the_name_is_not_a_program() {
    let (a, b) = dirs("dir_not_program");
    fs::create_dir(a.join(TOOL)).unwrap();
    let in_b = file(&b, TOOL);
    let found = which_in(OsStr::new(TOOL), Some(&path_var(&[&a, &b])));
    cleanup(&a);
    assert_eq!(found, Some(in_b));
}

#[test]
fn a_missing_dir_on_path_is_passed_over() {
    let (a, b) = dirs("missing_dir");
    let in_b = file(&b, TOOL);
    let missing = a.join("not-there");
    let found = which_in(OsStr::new(TOOL), Some(&path_var(&[&missing, &b])));
    cleanup(&a);
    assert_eq!(found, Some(in_b));
}

#[test]
fn a_path_with_a_separator_is_checked_as_given_without_path() {
    let (a, b) = dirs("separator_path");
    let in_a = file(&a, TOOL);
    file(&b, TOOL);
    let rows = [
        ("an existing program", in_a.clone(), Some(in_a.clone())),
        ("an absent file", a.join("absent"), None),
        // Windows has no exec bit in a file's mode.
        #[cfg(unix)]
        ("a non-executable file", set_mode(file(&a, "plain"), 0o644), None),
    ];
    let found: Vec<_> = rows.iter().map(|(_, given, _)| which_in(given.as_os_str(), Some(&path_var(&[&b])))).collect();
    cleanup(&a);
    for ((case, _, expected), found) in rows.iter().zip(found) {
        assert_eq!(&found, expected, "{case}");
    }
}

/// `dir` as a relative path that resolves to it from this process's cwd: one `..` per cwd component, then `dir`.
// Builds unix paths: a `/` root to strip.
#[cfg(unix)]
fn relative_to_cwd(dir: &Path) -> PathBuf {
    let ups = std::env::current_dir().unwrap().components().count();
    let mut relative: PathBuf = std::iter::repeat_n("..", ups).collect();
    relative.push(dir.strip_prefix("/").unwrap());
    relative
}

// Builds unix PATH values: `/`-rooted paths and `:` separators. Its Windows rows are in `which_in_pathext_cases`.
#[cfg(unix)]
#[test]
fn entries_that_are_not_absolute_are_skipped() {
    let (a, b) = dirs("not_absolute");
    file(&a, TOOL);
    let in_b = file(&b, TOOL);
    let rel_a = relative_to_cwd(&a);
    let rel_a_then_b = std::env::join_paths([rel_a.as_path(), b.as_path()]).unwrap();
    let rows: [(&str, OsString, Option<PathBuf>); 3] = [
        ("relative entry alone", rel_a.clone().into_os_string(), None),
        ("relative entry, then absolute", rel_a_then_b, Some(in_b.clone())),
        ("empty entry, then absolute", OsString::from(format!(":{}", b.display())), Some(in_b)),
    ];
    let found: Vec<_> = rows.iter().map(|(_, path, _)| which_in(OsStr::new(TOOL), Some(path))).collect();
    cleanup(&a);
    for ((case, _, expected), found) in rows.iter().zip(found) {
        assert_eq!(&found, expected, "{case}");
    }
}

#[test]
fn no_path_gives_none() {
    assert_eq!(which_in(OsStr::new(TOOL), None), None);
}

/// Rows only Windows has: PATHEXT's extensions appended, and a drive-less entry skipped. Names are compared ASCII
/// case-insensitively, since the extension found is written as PATHEXT writes it.
#[cfg(windows)]
#[test]
fn which_in_pathext_cases() {
    let (a, b) = dirs("pathext");
    file(&a, "tool.EXE");
    file(&a, "stub.cmd");
    file(&a, "lone.exe");
    file(&b, "lone.exe");
    // `\...\a`: rooted but with no drive, so not absolute on Windows; resolved, it would find a's lone.exe.
    let a_without_drive: PathBuf = a.components().skip(1).collect();
    let stub_as_path = a.join("stub");
    let rows: [(&str, &str, OsString, Option<PathBuf>); 4] = [
        ("PATHEXT appends .EXE", "tool", path_var(&[&a]), Some(a.join("tool.EXE"))),
        ("PATHEXT appends .CMD", "stub", path_var(&[&a]), Some(a.join("stub.cmd"))),
        (
            "drive-less entry skipped, absolute tried",
            "lone.exe",
            path_var(&[&a_without_drive, &b]),
            Some(b.join("lone.exe")),
        ),
        ("a path is not given PATHEXT's extensions", stub_as_path.to_str().unwrap(), path_var(&[&b]), None),
    ];
    let found: Vec<_> = rows.iter().map(|(_, name, path, _)| which_in(OsStr::new(name), Some(path))).collect();
    cleanup(&a);
    for ((case, _, _, expected), found) in rows.iter().zip(found) {
        let same = match (&found, expected) {
            (Some(found), Some(expected)) => found.as_os_str().eq_ignore_ascii_case(expected),
            (found, expected) => found.is_none() && expected.is_none(),
        };
        assert!(same, "{case}: found {found:?}, expected {expected:?}");
    }
}
