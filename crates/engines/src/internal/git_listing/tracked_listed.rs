use crate::asked_once::asked_once;
use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::EnginePorts;
use ports::TrackedEntry;
use std::path::Path;

pub(crate) fn tracked_listed(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<TrackedEntry>, Stop> {
    asked_once(&ports.memo.listed, top, || {
        ports.repo.tracked_entries(top).map_err(|err| git_stop(err, ports))
    })
}
