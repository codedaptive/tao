use std::ffi::OsString;
use std::path::{Component, Path, PathBuf, Prefix};

pub(crate) fn path_from(cwd: &Path, folder: &Path) -> PathBuf {
    if let (Some(from), Some(to)) = (drive(cwd), drive(folder)) {
        if from != to {
            return folder.to_path_buf();
        }
    }
    let (cwd, folder) = (normalized(cwd), normalized(folder));
    let common = cwd.iter().zip(&folder).take_while(|(a, b)| a == b).count();
    let mut relative: PathBuf = cwd[common..].iter().map(|_| "..").collect();
    relative.extend(&folder[common..]);
    relative
}

fn drive(path: &Path) -> Option<OsString> {
    let Component::Prefix(prefix) = path.components().next()? else {
        return None;
    };
    let key = match prefix.kind() {
        Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => OsString::from(format!("{}:", letter as char)),
        Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
            let mut key = OsString::from(r"\\");
            key.push(server);
            key.push(r"\");
            key.push(share);
            key
        }
        Prefix::Verbatim(name) | Prefix::DeviceNS(name) => name.to_os_string(),
    };
    Some(key.to_ascii_uppercase())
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
