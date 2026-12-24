use ports::{FileKind, Files};
use std::path::Path;

pub(crate) fn is_folder_not_followed(files: &dyn Files, path: &Path) -> bool {
    files.read_link_info(path).is_ok_and(|info| info.kind == FileKind::Folder)
}
