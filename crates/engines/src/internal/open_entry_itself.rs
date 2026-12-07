//! `open_entry_itself`: a Windows entry, file or folder, opened as itself without delete sharing, with a link refused
//! and another reparse point opened again, followed. It touches the real filesystem, so it has no unit-test sibling;
//! its proof is the Windows runs of shellcheck/integration/read_head_tests.rs and
//! ast_grep/integration/open_in_folder_tests.rs. std's `OpenOptionsExt` gives every flag it needs, so it has no
//! `unsafe`.

use crate::opened::Opened;
use crate::reopen_followed::reopen_followed;
use std::fs::OpenOptions;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

/// Opens a reparse point (a symbolic link, a junction, a OneDrive or compressed file) itself rather than through it.
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// Lets the open take a folder as well as a file, so a folder or a junction at the path is opened rather than failing
/// the open.
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
/// The flags of the first open: the entry itself, folder or file.
const ENTRY_ITSELF: u32 = FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS;
/// FILE_SHARE_READ | FILE_SHARE_WRITE without FILE_SHARE_DELETE, which std's default share mode includes: while a
/// handle is open, no one can open its entry for delete, so the entry cannot be renamed, replaced or removed.
const SHARE_NO_DELETE: u32 = 0x1 | 0x2;

/// The entry at `path` opened read-only, as itself, without delete sharing. A symbolic link or a junction (std's
/// `is_symlink`) is `Opened::Link`, never followed. Another reparse point (a OneDrive, compressed or deduplicated
/// entry) opened itself is not read through its filter, so `path` is opened again, followed, with the same sharing
/// and `FILE_FLAG_BACKUP_SEMANTICS`, while the first handle still holds the entry against a rename or a swap between
/// the two opens; the `Opened::Entry` then carries both, the second as `read` and the first as `held`, so the caller
/// decides how long the entry itself stays held. Any other entry is the first handle as `read`, with `held` `None`.
/// The caller checks from `read`'s metadata whether it is the file or the folder it needs. A failed open, or a failed
/// metadata read of the first handle, is the `io::Error`.
pub(crate) fn open_entry_itself(path: &Path) -> std::io::Result<Opened> {
    let mut options = OpenOptions::new();
    options.read(true).share_mode(SHARE_NO_DELETE);
    let first = options.clone().custom_flags(ENTRY_ITSELF).open(path)?;
    let meta = first.metadata()?;
    if meta.file_type().is_symlink() {
        return Ok(Opened::Link);
    }
    if reopen_followed(meta.file_attributes()) {
        let read = options.custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(path)?;
        return Ok(Opened::Entry { read, held: Some(first) });
    }
    Ok(Opened::Entry { read: first, held: None })
}
