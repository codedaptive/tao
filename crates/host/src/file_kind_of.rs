use ports::FileKind;
use std::fs::FileType;

pub(crate) fn file_kind_of(ty: FileType) -> FileKind {
    match () {
        _ if ty.is_symlink() => FileKind::Link,
        _ if ty.is_dir() => FileKind::Folder,
        _ if ty.is_file() => FileKind::File,
        _ => FileKind::Other,
    }
}
