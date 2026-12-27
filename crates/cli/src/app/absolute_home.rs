use crate::{Home, UsageError};
use engines::HOME_VAR;
use std::path::PathBuf;

pub(crate) fn absolute_home(home: Home) -> Result<Option<PathBuf>, UsageError> {
    match home {
        Home::Unset => Ok(None),
        Home::Absolute(path) => Ok(Some(path)),
        Home::NotAbsolute(path) => Err(UsageError {
            what: format!("{HOME_VAR} is not absolute ({})", path.display()),
            fix: format!("Set {HOME_VAR} to an absolute folder, then run the command again."),
        }),
    }
}
