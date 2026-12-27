use super::refusal;
use crate::look_why::LookWhy;
use crate::metadata_refusal::metadata_refusal;
use rules::HomeSetting;
use std::fs;
use std::io;
use std::path::Path;

pub(super) fn ensure_folder(folder: &Path, setting: Option<HomeSetting>) -> io::Result<()> {
    let looked = match fs::symlink_metadata(folder) {
        Ok(looked) => looked,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return fs::create_dir(folder),
        Err(e) => return Err(e),
    };
    match (metadata_refusal(&looked, true), setting) {
        (None, _) => Ok(()),
        (Some(LookWhy::SymbolicLink | LookWhy::ReparsePoint), Some(setting)) => {
            let error = refusal(folder);
            Err(io::Error::new(error.kind(), format!("{error} (override: {})", setting.name())))
        }
        (Some(_), _) => Err(refusal(folder)),
    }
}
