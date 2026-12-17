// codechi:test zit
//! ZUT for install_paths_under.rs: every path under one home folder, as the install contract and SPEC-platforms
//! ("Names and folders") name them on each platform.

use std::path::{Path, PathBuf};

use super::InstallPaths;

#[cfg(not(windows))]
#[test]
fn the_paths_under_a_home() {
    assert_eq!(
        InstallPaths::under(Path::new("/home/ann")),
        InstallPaths {
            bin_dir: PathBuf::from("/home/ann/.local/bin"),
            binary: PathBuf::from("/home/ann/.local/bin/cctao"),
            state_dir: PathBuf::from("/home/ann/.local/state/cctao"),
            record: PathBuf::from("/home/ann/.local/state/cctao/installed"),
        }
    );
}

#[cfg(windows)]
#[test]
fn the_paths_under_a_home() {
    assert_eq!(
        InstallPaths::under(Path::new(r"C:\Users\ann")),
        InstallPaths {
            bin_dir: PathBuf::from(r"C:\Users\ann\.local\bin"),
            binary: PathBuf::from(r"C:\Users\ann\.local\bin\cctao.exe"),
            state_dir: PathBuf::from(r"C:\Users\ann\.local\state\cctao"),
            record: PathBuf::from(r"C:\Users\ann\.local\state\cctao\installed"),
        }
    );
}
