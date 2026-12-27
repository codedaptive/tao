use super::{follow_file, follow_folders};
use std::path::{Path, PathBuf};

pub(super) fn append_through_links(
    files: &dyn ports::Files,
    home: Option<&Path>,
    folders: &[&str],
    file_name: &str,
    line: &str,
    prepare: impl FnOnce(&Path) -> bool,
) -> Option<PathBuf> {
    let home = home.filter(|home| !home.as_os_str().is_empty())?;
    let folder = follow_folders(home, folders, true).ok()??;
    let target = follow_file(&folder.join(file_name)).ok()?;
    if !prepare(&target) {
        return None;
    }
    files.append(&target, format!("{line}\n").as_bytes()).ok()?;
    Some(folder)
}
