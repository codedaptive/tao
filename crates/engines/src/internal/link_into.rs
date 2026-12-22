use ports::{FileError, FileKind, Files};
use std::path::Path;

pub(crate) fn link_into(target: &Path, link: &Path, files: &dyn Files) -> Result<(), FileError> {
    if let Some(parent) = link.parent() {
        files.make_dir_all(parent)?;
    }
    if files.read_link_info(link).is_ok_and(|info| info.kind == FileKind::Folder) {
        files.remove_entry(link)?;
    }
    files.make_link(target, link)
}
