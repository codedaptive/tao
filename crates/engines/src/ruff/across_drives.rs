use std::ffi::OsString;
use std::path::{Component, Path, Prefix};

pub(crate) fn across_drives(cwd: &Path, folder: &Path) -> bool {
    matches!((drive(cwd), drive(folder)), (Some(from), Some(to)) if from != to)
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
