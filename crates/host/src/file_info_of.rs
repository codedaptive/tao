use crate::file_kind_of::file_kind_of;
use ports::FileInfo;
use std::fs::Metadata;

pub(crate) fn file_info_of(meta: &Metadata) -> FileInfo {
    FileInfo { kind: file_kind_of(meta.file_type()), len: meta.len() }
}
