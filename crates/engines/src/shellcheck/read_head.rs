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

/// `path` opened when it is a regular file. The open uses FILE_FLAG_OPEN_REPARSE_POINT, so a symlink or other
/// reparse point is opened itself, not followed, and is `None`, as is anything else the opened file's metadata does
/// not call a regular file. Windows keeps named pipes out of the file tree, so there is no FIFO to wait on.
#[cfg(windows)]
fn open_regular(path: &Path) -> Option<File> {
    use std::fs::OpenOptions;
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    let file = OpenOptions::new().read(true).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return None;
    }
    Some(file)
}
