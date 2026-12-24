use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf, Prefix, MAIN_SEPARATOR_STR};

pub fn folded(path: &Path) -> PathBuf {
    let mut key = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => continue,
            Component::ParentDir if key.file_name().is_some() => {
                key.pop();
            }
            Component::ParentDir if key.has_root() => continue,
            Component::Normal(name) => push_name(&mut key, name),
            _ => key.push(component),
        }
    }
    key
}

fn push_name(key: &mut PathBuf, name: &OsStr) {
    let separated = match key.components().next_back() {
        None | Some(Component::RootDir) => true,
        Some(Component::Prefix(p)) => matches!(p.kind(), Prefix::Disk(_)),
        _ => false,
    };
    if !separated {
        key.as_mut_os_string().push(MAIN_SEPARATOR_STR);
    }
    key.as_mut_os_string().push(name);
}
