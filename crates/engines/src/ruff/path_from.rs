use super::across_drives;
use program_path::folded;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

pub(crate) fn path_from(cwd: &Path, folder: &Path) -> PathBuf {
    if across_drives(cwd, folder) {
        return folder.to_path_buf();
    }
    let (cwd, folder) = (folded_parts(cwd), folded_parts(folder));
    let common = cwd.iter().zip(&folder).take_while(|(a, b)| a == b).count();
    let mut relative: PathBuf = cwd[common..].iter().map(|_| "..").collect();
    relative.extend(&folder[common..]);
    relative
}

fn folded_parts(path: &Path) -> Vec<OsString> {
    folded(path)
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_os_string()),
            _ => None,
        })
        .collect()
}
