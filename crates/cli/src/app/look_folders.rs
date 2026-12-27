use super::inspect_entry::inspect_entry;
use crate::home_files::follow_folders;
use crate::output::Seen;
use rules::HomeSetting::{self, RecordsThroughLinks};
use std::path::{Path, PathBuf};

pub(super) fn look_folders(home: &Path, folders: &[&str], follow: bool, setting: Option<HomeSetting>) -> Seen<PathBuf> {
    let refusal = |path: &Path, why: String| match setting {
        Some(RecordsThroughLinks) => Seen::NotRead(why),
        _ => Seen::NotRead(format!("{} {why}", path.display())),
    };
    if follow {
        return match follow_folders(home, folders, false) {
            Ok(Some(path)) => Seen::Read(path),
            Ok(None) => Seen::Missing,
            Err((path, why)) => refusal(&path, why),
        };
    }
    let mut path = home.to_path_buf();
    for name in folders {
        path.push(name);
        match inspect_entry(&path, true) {
            Ok(Seen::Read(_)) => {}
            Ok(Seen::Missing) => return Seen::Missing,
            Ok(Seen::NotRead(why)) => return refusal(&path, why),
            Err(why) => return refusal(&path, setting.map_or_else(|| why.to_string(), |key| why.with_setting(key))),
        }
    }
    Seen::Read(path)
}
