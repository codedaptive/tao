use crate::beside_top::beside_top;
use crate::failed::failed;
use crate::make_link::make_link;
use crate::types::Stop;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn link_beside_top(top: &Path, copy: &Path, links: &mut Vec<PathBuf>) -> Result<(), Stop> {
    let (Some(parent), Some(top_name), Some(copy_parent)) = (top.parent(), top.file_name(), copy.parent()) else {
        return Ok(());
    };
    let names = fs::read_dir(parent)
        .and_then(|entries| entries.map(|entry| entry.map(|entry| entry.file_name())).collect())
        .map_err(|err| failed(format!("cannot list {} to link beside the base copy: {err}", parent.display())))?;
    for name in beside_top(names, top_name) {
        let target = parent.join(&name);
        if !target.exists() {
            continue;
        }
        let place = copy_parent.join(&name);
        make_link(&target, &place)
            .map_err(|err| failed(format!("cannot link {} into the base copy: {err}", name.to_string_lossy())))?;
        links.push(place);
    }
    Ok(())
}
