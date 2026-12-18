use crate::beside_top::beside_top;
use crate::make_link::make_link;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn link_beside_top(top: &Path, copy: &Path, links: &mut Vec<PathBuf>) {
    let (Some(parent), Some(top_name), Some(copy_parent)) = (top.parent(), top.file_name(), copy.parent()) else {
        return;
    };
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    let names = entries.flatten().map(|entry| entry.file_name()).collect();
    for name in beside_top(names, top_name) {
        let target = parent.join(&name);
        if !target.exists() {
            continue;
        }
        let place = copy_parent.join(name);
        match make_link(&target, &place) {
            Ok(()) => links.push(place),
            Err(e) => eprintln!("cctao: cannot link {} into the base copy: {e}", target.display()),
        }
    }
}
