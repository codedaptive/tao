use super::across_drives;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

pub(crate) fn path_from(cwd: &Path, folder: &Path) -> PathBuf {
    if across_drives(cwd, folder) {
        return folder.to_path_buf();
    }
    let (cwd, folder) = (normalized(cwd), normalized(folder));
    let common = cwd.iter().zip(&folder).take_while(|(a, b)| a == b).count();
    let mut relative: PathBuf = cwd[common..].iter().map(|_| "..").collect();
    relative.extend(&folder[common..]);
    relative
}

fn normalized(path: &Path) -> Vec<OsString> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_os_string()),
            Component::ParentDir => {
                parts.pop();
            }
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    parts
}
