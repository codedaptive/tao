use ports::{FileKind, Files};

use std::path::{Component, Path};

pub(crate) fn is_regular_file(top: &Path, path: &Path, files: &dyn Files) -> bool {
    let Ok(below) = path.strip_prefix(top) else {
        return false;
    };
    let mut walked = top.to_path_buf();
    let mut last_is_file = false;
    for component in below.components() {
        let Component::Normal(name) = component else {
            return false;
        };
        walked.push(name);
        match files.read_link_info(&walked) {
            Ok(meta) if meta.kind == FileKind::Folder => last_is_file = false,
            Ok(meta) if meta.kind == FileKind::File => last_is_file = true,
            _ => return false,
        }
    }
    last_is_file
}
