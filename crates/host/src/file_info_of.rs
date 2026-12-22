use crate::file_kind_of::file_kind_of;
use ports::{FileInfo, FileKind};
use std::fs::Metadata;

pub(crate) fn file_info_of(meta: &Metadata) -> FileInfo {
    let kind = file_kind_of(meta.file_type());
    let len = if kind == FileKind::File { meta.len() } else { 0 };
    FileInfo { kind, len }
}
