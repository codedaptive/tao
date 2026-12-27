use crate::look_why::LookWhy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FolderLook {
    Absent,
    Refused(LookWhy),
    Folder(Option<(u64, u64)>),
}
