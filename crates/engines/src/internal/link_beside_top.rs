use crate::beside_top::beside_top;
use crate::failed::failed;
use crate::link_into::link_into;
use crate::types::Stop;
use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn link_beside_top(top: &Path, copy: &Path, links: &mut Vec<PathBuf>, files: &dyn Files) -> Result<(), Stop> {
    let (Some(parent), Some(top_name), Some(copy_parent)) = (top.parent(), top.file_name(), copy.parent()) else {
        return Ok(());
    };
    let entries = files.list(parent)
        .map_err(|err| failed(format!("cannot list {} to link beside the base copy: {err}", parent.display())))?;
    for name in beside_top(entries.into_iter().map(|entry| entry.name).collect(), top_name) {
        let target = parent.join(&name);
        if files.read_info(&target).is_err() {
            continue;
        }
        let place = copy_parent.join(&name);
        link_into(&target, &place, files)
            .map_err(|err| failed(format!("cannot link {} into the base copy: {err}", name.to_string_lossy())))?;
        links.push(place);
    }
    Ok(())
}
