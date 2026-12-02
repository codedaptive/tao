//! `InstallHost::real`: the install host from the real environment, terminal and running binary.

use std::ffi::OsString;
use std::fs;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};

use super::{InstallHost, InstallPaths, PACKAGE_PREFIXES};
use crate::home_folder::home_folder;
use crate::home_var::HOME_VAR;
use crate::UsageError;

impl InstallHost {
    /// The home folder (`home_folder`: HOME; USERPROFILE on Windows), PATH, the running binary (links resolved, so a
    /// link to it reads as the file it points at), `cwd`, the package-manager prefixes, and interactive when stdin
    /// and stderr are both terminals: the harness picker reads its answer on stdin and asks on stderr. A
    /// `UsageError` when the home folder is unset, empty or not absolute, or the running binary cannot be found, its
    /// `what` and `fix` by cause; `host_from` decides. When the running binary is the placed binary
    /// (`InstallPaths::under(home).binary`), `exe` is that placed path, so the plan sees it whatever path form names
    /// each.
    pub fn real(cwd: &Path) -> Result<InstallHost, UsageError> {
        let mut host = host_from(
            home_folder(),
            std::env::var_os("PATH"),
            std::env::current_exe().and_then(fs::canonicalize),
            cwd,
            io::stdin().is_terminal() && io::stderr().is_terminal(),
        )?;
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

/// The host from the values `real` read. The home folder unset or empty (`None`), checked first (install has
/// nowhere to put anything): what `<HOME_VAR> is not set`, fix to set it. Not absolute, checked next (the install
/// record holds paths under it, and its reader keeps absolute ones only): what `<HOME_VAR> is not an absolute path:
/// <home>`, fix to set it to an absolute path. `HOME_VAR` is HOME, USERPROFILE on Windows. The binary's error `e`:
/// what `cannot find the running binary: <e>`, fix to run cctao from its file. PATH is kept as read: `None` when
/// unset, an empty value as `Some` of it.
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
