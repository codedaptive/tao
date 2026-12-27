use super::FileKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileInfo {
    pub kind: FileKind,
    pub len: u64,
    pub identity: Option<(u64, u64)>,
    pub mode: Option<u32>,
    pub reparse_point: bool,
}
