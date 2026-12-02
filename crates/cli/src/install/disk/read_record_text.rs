//! `read_record_text`: the text of the install record, refusing anything at its path that is not a plain file.
//!
//! No sibling ZUT: it reads the disk, which a unit test may not (rule 11), so the zone integration target
//! `tests/install` (record.rs, uninstall.rs) proves it on a temporary home folder.

use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

/// The text of the install record at `record`, or `None` when nothing is there. The path is looked at with
/// `symlink_metadata`, so a link is never followed: a symbolic link at `record` is refused as one ("is a symbolic
/// link, not the install record cctao install writes"), and anything else that is not a regular file is
/// refused as "is not a file". A regular file is then opened read-only and read only when the opened handle passes
/// `opened_as_looked`; else it is refused as "changed while it was being read". On unix that is the device and inode
/// looked at first, so a link or another file swapped in between the look and the open is refused. On Windows the
/// file is opened with `FILE_FLAG_OPEN_REPARSE_POINT`, so a link swapped in is opened itself and refused as
/// "changed while it was being read"; a swap to another regular file between the look and the open is not caught
/// there, since stable std gives no file identity on Windows. Each refusal is an `io::Error` of kind `Other` naming `record`.
pub(crate) fn read_record_text(record: &Path) -> io::Result<Option<String>> {
    let looked = match fs::symlink_metadata(record) {
        Ok(looked) => looked,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if looked.file_type().is_symlink() {
        return Err(refusal(record, "is a symbolic link"));
    }
    if !looked.is_file() {
        return Err(refusal(record, "is not a file"));
    }
    let mut file = read_options().open(record)?;
    if !opened_as_looked(&looked, &file.metadata()?) {
        return Err(refusal(record, "changed while it was being read"));
    }
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok(Some(text))
}

/// `<record> <what>, not the install record cctao install writes`.
fn refusal(record: &Path, what: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::Other,
        format!("{} {what}, not the install record cctao install writes", record.display()),
    )
}

/// Read-only; on Windows also `FILE_FLAG_OPEN_REPARSE_POINT`, so a link at the path is opened itself, not followed.
fn read_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, FILE_FLAG_OPEN_REPARSE_POINT);
    options
}

/// Whether the opened handle is the file looked at: the same device and inode.
#[cfg(unix)]
fn opened_as_looked(looked: &fs::Metadata, opened: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    looked.dev() == opened.dev() && looked.ino() == opened.ino()
}

/// Whether the opened handle is a regular file and no reparse point (a symlink or junction swapped in). Stable std
/// gives no file identity on Windows, so another regular file swapped in passes.
#[cfg(windows)]
fn opened_as_looked(_looked: &fs::Metadata, opened: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    opened.is_file() && opened.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
}

/// Win32 `FILE_FLAG_OPEN_REPARSE_POINT`: open a reparse point (a symlink or junction) itself instead of its target.
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// Win32 `FILE_ATTRIBUTE_REPARSE_POINT`: the file is a reparse point, such as a symlink or junction.
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
