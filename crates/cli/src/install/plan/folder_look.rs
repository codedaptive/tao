//! `FolderLook`: what one look at a state folder found.

/// Nothing there; refused, with `metadata_refusal`'s what; or a folder, with its (device, inode) on unix and None
/// elsewhere, where stable std gives no folder identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FolderLook {
    Absent,
    Refused(&'static str),
    Folder(Option<(u64, u64)>),
}
