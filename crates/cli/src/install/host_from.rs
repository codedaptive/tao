use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use engines::HOME_VAR;

use super::{InstallHost, PACKAGE_PREFIXES};
use crate::{Home, UsageError};

pub(crate) fn host_from(
    home: Home,
    path_var: Option<OsString>,
    exe: io::Result<PathBuf>,
    cwd: &Path,
    interactive: bool,
) -> Result<InstallHost, UsageError> {
    let home = match home {
        Home::Unset => return Err(UsageError {
            what: format!("{HOME_VAR} is not set"),
            fix: format!("Set {HOME_VAR} to your home folder, then run the command again."),
        }),
        Home::NotAbsolute(path) => return Err(UsageError {
            what: format!("{HOME_VAR} is not an absolute path: {}", path.display()),
            fix: format!("Set {HOME_VAR} to the absolute path of your home folder, then run the command again."),
        }),
        Home::Absolute(path) => path,
    };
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
