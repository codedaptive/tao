use crate::file_kind_of::file_kind_of;
use ports::{FileInfo, FileKind};
use std::fs::Metadata;

pub(crate) fn file_info_of(meta: &Metadata) -> FileInfo {
    let kind = file_kind_of(meta.file_type());
    let len = if kind == FileKind::File { meta.len() } else { 0 };
    #[cfg(unix)]
    let (identity, mode) = {
        use std::os::unix::fs::MetadataExt;
        (Some((meta.dev(), meta.ino())), Some(meta.mode() & 0o777))
    };
    #[cfg(not(unix))]
    let (identity, mode) = (None, None);
    #[cfg(windows)]
    let reparse_point = {
        use std::os::windows::fs::MetadataExt;
        crate::is_reparse_point(meta.file_attributes())
    };
    #[cfg(not(windows))]
    let reparse_point = false;
    FileInfo { kind, len, identity, mode, reparse_point }
}
