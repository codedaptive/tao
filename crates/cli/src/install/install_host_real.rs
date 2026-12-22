use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use engines::HOME_VAR;

use super::{InstallHost, InstallPaths, PACKAGE_PREFIXES};
use crate::UsageError;

impl InstallHost {
    pub fn real(
        home: Option<PathBuf>,
        path_var: Option<OsString>,
        exe: io::Result<PathBuf>,
        cwd: &Path,
        interactive: bool,
    ) -> Result<InstallHost, UsageError> {
        let mut host = host_from(home, path_var, exe, cwd, interactive)?;
        let placed = InstallPaths::under(&host.home).binary;
        if is_placed(&placed, &host.exe) {
            host.exe = placed;
        }
        Ok(host)
    }
}

/// Whether the canonical `exe` is the file at `placed`: `placed` canonicalizes and names the same path. On Windows
/// the two canonical forms (each beginning `\\?\`) are compared with ASCII case ignored, as Windows compares names.
fn is_placed(placed: &Path, exe: &Path) -> bool {
    let Ok(placed) = fs::canonicalize(placed) else {
        return false;
    };
    if cfg!(windows) {
        placed.as_os_str().eq_ignore_ascii_case(exe)
    } else {
        placed == exe
    }
}

pub(crate) fn host_from(
    home: Option<PathBuf>,
    path_var: Option<OsString>,
    exe: io::Result<PathBuf>,
    cwd: &Path,
    interactive: bool,
) -> Result<InstallHost, UsageError> {
    let home = home.ok_or_else(|| UsageError {
        what: format!("{HOME_VAR} is not set"),
        fix: format!("Set {HOME_VAR} to your home folder, then run the command again."),
    })?;
    if !home.is_absolute() {
        return Err(UsageError {
            what: format!("{HOME_VAR} is not an absolute path: {}", home.display()),
            fix: format!("Set {HOME_VAR} to the absolute path of your home folder, then run the command again."),
        });
    }
    let exe = exe.map_err(|e| UsageError {
        what: format!("cannot find the running binary: {e}"),
        fix: "Run cctao from its file (not through a deleted or moved path), then try again.".to_string(),
    })?;
    Ok(InstallHost {
        home,
        path_var,
        exe,
        cwd: cwd.to_path_buf(),
        prefixes: PACKAGE_PREFIXES.iter().map(PathBuf::from).collect(),
        interactive,
    })
}
