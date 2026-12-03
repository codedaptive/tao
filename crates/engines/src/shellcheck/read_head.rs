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

/// `path` opened when it is a regular file, through `open_entry_itself`, without delete sharing: a plain file is
/// opened as itself, so it cannot be renamed, replaced or removed while it is open. A symbolic link or a junction is
/// `None` without being followed; another reparse point (a OneDrive, compressed or deduplicated file) is read through
/// the second, followed handle `open_entry_itself` returns, also opened without delete sharing, and the handle on the
/// entry itself is dropped when this returns: `read_head` reads the file once, through the read handle alone. Anything
/// the read handle's metadata does not call a regular file is `None`. Windows keeps named pipes out of the file tree,
/// so there is no FIFO to wait on.
#[cfg(windows)]
fn open_regular(path: &Path) -> Option<File> {
    use crate::open_entry_itself::open_entry_itself;
    use crate::opened::Opened;
    match open_entry_itself(path).ok()? {
        Opened::Link => None,
        Opened::Entry { read, .. } => read.metadata().ok()?.is_file().then_some(read),
    }
}
