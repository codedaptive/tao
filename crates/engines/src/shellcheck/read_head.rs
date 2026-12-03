//! `read_head`: the first bytes of a regular file, read without following a symlink or blocking on a FIFO. It
//! touches the real filesystem, so its tests are the zone integration tests in integration/read_head_tests.rs and it
//! has no unit-test sibling.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// The most bytes read: a first line of up to 256 bytes and the byte after it, which tells a 256-byte line ended by
/// `\n` from a longer one.
const HEAD_BYTES: u64 = 257;

/// The first 257 bytes of `path`, or all of it when shorter; `None` unless `path` is a regular file that can be read,
/// opened as `open_regular` says. Any error is `None`.
pub(crate) fn read_head(path: &Path) -> Option<Vec<u8>> {
    let mut head = Vec::new();
    open_regular(path)?.take(HEAD_BYTES).read_to_end(&mut head).ok()?;
    Some(head)
}

/// `path` opened when it is a regular file. A symlink is `None` without being followed: `symlink_metadata` checks the
/// path, and the open uses `O_NOFOLLOW` in case the path changes between the two. The open also uses `O_NONBLOCK`, so
/// a path swapped for a FIFO after the check is not waited on; the opened file's own metadata must then say a regular
/// file again.
#[cfg(unix)]
fn open_regular(path: &Path) -> Option<File> {
    use std::fs::OpenOptions;
    use std::os::unix::fs::OpenOptionsExt;
    if !std::fs::symlink_metadata(path).ok()?.file_type().is_file() {
        return None;
    }
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?;
    if !file.metadata().ok()?.file_type().is_file() {
        return None;
    }
    Some(file)
}

/// `path` opened when it is a regular file. The first open uses FILE_FLAG_OPEN_REPARSE_POINT and no delete sharing, so
/// a reparse point is opened itself, not followed, and the entry cannot be renamed, replaced or removed while it is
/// open; it also uses FILE_FLAG_BACKUP_SEMANTICS, so a junction at the path (a folder) is opened and refused rather
/// than failing the open. A symbolic link or a junction (std's `is_symlink`) is `None`. Another reparse point (a
/// OneDrive, compressed or deduplicated file) opened itself is not read through its filter, so `path` is opened again,
/// followed, with the same sharing while the first handle is held, and that second handle is read. Anything the read
/// handle's metadata does not call a regular file is `None`. Windows keeps named pipes out of the file tree, so there
/// is no FIFO to wait on.
#[cfg(windows)]
fn open_regular(path: &Path) -> Option<File> {
    use crate::reopen_followed::reopen_followed;
    use std::fs::OpenOptions;
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    /// Lets the first open take a folder too, so a junction at the path is opened and refused as a link.
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    /// FILE_SHARE_READ | FILE_SHARE_WRITE without FILE_SHARE_DELETE, which std's default share mode includes.
    const SHARE_NO_DELETE: u32 = 0x1 | 0x2;
    let mut options = OpenOptions::new();
    options.read(true).share_mode(SHARE_NO_DELETE);
    let itself = FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS;
    let first = options.clone().custom_flags(itself).open(path).ok()?;
    let meta = first.metadata().ok()?;
    let is_link = meta.file_type().is_symlink();
    if is_link {
        return None;
    }
    let (file, meta) = if reopen_followed(meta.file_attributes(), is_link) {
        let followed = options.open(path).ok()?;
        let meta = followed.metadata().ok()?;
        (followed, meta)
    } else {
        (first, meta)
    };
    meta.is_file().then_some(file)
}
