// codechi:test zut

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::host_from::host_from;
use super::InstallHost;
use crate::{Home, UsageError};

pub(super) fn abs(path: &str) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(format!("C:{path}"))
    } else {
        PathBuf::from(path)
    }
}

fn exe() -> io::Result<PathBuf> {
    Ok(abs("/opt/tools/cctao"))
}

pub(super) fn gone() -> io::Result<PathBuf> {
    Err(io::Error::new(io::ErrorKind::NotFound, "gone"))
}

#[cfg(not(windows))]
fn home_not_set() -> UsageError {
    UsageError {
        what: "HOME is not set".to_string(),
        fix: "Set HOME to your home folder, then run the command again.".to_string(),
    }
}

#[cfg(windows)]
fn home_not_set() -> UsageError {
    UsageError {
        what: "USERPROFILE is not set".to_string(),
        fix: "Set USERPROFILE to your home folder, then run the command again.".to_string(),
    }
}

#[cfg(not(windows))]
fn home_not_absolute() -> UsageError {
    UsageError {
        what: "HOME is not an absolute path: home/ann".to_string(),
        fix: "Set HOME to the absolute path of your home folder, then run the command again.".to_string(),
    }
}

#[cfg(windows)]
fn home_not_absolute() -> UsageError {
    UsageError {
        what: "USERPROFILE is not an absolute path: home/ann".to_string(),
        fix: "Set USERPROFILE to the absolute path of your home folder, then run the command again.".to_string(),
    }
}

#[cfg(not(windows))]
fn prefixes() -> Vec<PathBuf> {
    vec![PathBuf::from("/opt/homebrew"), PathBuf::from("/usr/local")]
}

#[cfg(windows)]
fn prefixes() -> Vec<PathBuf> {
    Vec::new()
}

#[test]
fn every_value_lands_in_its_field() {
    let host = host_from(Home::Absolute(abs("/home/ann")), Some(OsString::from("/usr/bin:/bin")), exe(), &abs("/work"), true);
    assert_eq!(
        host,
        Ok(InstallHost {
            home: abs("/home/ann"),
            path_var: Some(OsString::from("/usr/bin:/bin")),
            exe: abs("/opt/tools/cctao"),
            cwd: abs("/work"),
            prefixes: prefixes(),
            interactive: true,
        })
    );
}

#[test]
fn home_unset_says_to_set_the_home_variable() {
    assert_eq!(host_from(Home::Unset, None, exe(), Path::new("/w"), false), Err(home_not_set()));
}

#[test]
fn home_is_checked_before_the_binary() {
    assert_eq!(host_from(Home::Unset, None, gone(), Path::new("/w"), false), Err(home_not_set()));
}

#[test]
fn a_relative_home_says_to_set_an_absolute_home() {
    for (case, home, expected) in [
        ("relative home", "home/ann", home_not_absolute()),
        ("empty home", "", UsageError {
            what: format!("{} is not an absolute path: ", engines::HOME_VAR),
            ..home_not_absolute()
        }),
    ] {
        let host = host_from(Home::NotAbsolute(PathBuf::from(home)), None, exe(), Path::new("/w"), false);
        assert_eq!(host, Err(expected), "{case}");
    }
}

#[test]
fn a_relative_home_is_checked_before_the_binary() {
    let host = host_from(Home::NotAbsolute(PathBuf::from("home/ann")), None, gone(), Path::new("/w"), false);
    assert_eq!(host, Err(home_not_absolute()));
}

#[test]
fn an_unset_path_is_none() {
    let host = host_from(Home::Absolute(abs("/home/ann")), None, exe(), Path::new("/w"), false).unwrap();
    assert_eq!(host.path_var, None);
    assert!(!host.interactive);
}

#[test]
fn an_empty_path_stays_an_empty_path() {
    let host = host_from(Home::Absolute(abs("/home/ann")), Some(OsString::new()), exe(), Path::new("/w"), false);
    assert_eq!(host.map(|host| host.path_var), Ok(Some(OsString::from(""))));
}

#[test]
fn a_missing_binary_says_to_run_cctao_from_its_file_not_to_set_home() {
    let host = host_from(Home::Absolute(abs("/home/ann")), None, gone(), Path::new("/w"), false);
    assert_eq!(
        host,
        Err(UsageError {
            what: "cannot find the running binary: gone".to_string(),
            fix: "Run cctao from its file (not through a deleted or moved path), then try again.".to_string(),
        })
    );
}
