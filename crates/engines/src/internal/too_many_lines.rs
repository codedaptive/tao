use crate::failed::failed;
use crate::types::Stop;
use std::path::Path;

pub(crate) fn too_many_lines(full: &Path) -> Stop {
    failed(format!("{} has more lines than cctao counts", full.display()))
}
