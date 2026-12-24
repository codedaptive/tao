use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::host_from::host_from;
use super::is_placed::is_placed;
use super::{InstallHost, InstallPaths};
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
        if is_placed(fs::canonicalize(&placed), &host.exe) {
            host.exe = placed;
        }
        Ok(host)
    }
}
