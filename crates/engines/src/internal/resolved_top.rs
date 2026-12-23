use crate::types::Stop;
use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn resolved_top(top: &Path, files: &dyn Files) -> Result<PathBuf, Stop> {
    files.resolve_dir(top).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot resolve the repository top {}: {err}", top.display()),
    })
}
