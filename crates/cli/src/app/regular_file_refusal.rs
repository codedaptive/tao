use super::file_error_why::file_error_why;
use crate::look_refusal::look_refusal;
use ports::{FileError, FileKind, Files};
use std::path::Path;

pub(crate) fn regular_file_refusal(files: &dyn Files, file: &Path) -> Option<String> {
    match files.read_link_info(file) {
        Ok(info) if info.reparse_point => Some(format!("{} is a reparse point", file.display())),
        Ok(info) => look_refusal(
            false,
            info.kind == FileKind::Link,
            info.kind == FileKind::Folder,
            info.kind == FileKind::File,
            0,
        )
        .map(|why| format!("{} {why}", file.display())),
        Err(FileError::NotFound) => None,
        Err(e) => Some(format!("cannot look at {}: {}", file.display(), file_error_why(&e))),
    }
}
