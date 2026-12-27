use crate::asked_once::asked_once;
use crate::git_stop::git_stop;
use crate::resolved_top::resolved_top;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Path, PathBuf};

pub(crate) fn repo_top(folder: &Path, ports: EnginePorts<'_>) -> Result<PathBuf, Stop> {
    asked_once(&ports.memo.tops, folder, || {
        resolved_top(&ports.repo.top(folder).map_err(|err| git_stop(err, ports))?, ports.files)
    })
}
