use crate::is_folder_not_followed::is_folder_not_followed;
use ports::{FileError, Files};
use std::path::Path;

pub(crate) fn link_into(target: &Path, link: &Path, files: &dyn Files) -> Result<(), FileError> {
    if let Some(parent) = link.parent() {
        files.make_dir_all(parent)?;
    }
    if is_folder_not_followed(files, link) {
        files.remove_entry(link)?;
    }
    files.make_link(target, link)
}
