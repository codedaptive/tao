//! `read_record_text`: the text of the install record, refusing anything at its path that is not a plain file.
//!
//! No sibling ZUT: it reads the disk, which a unit test may not (rule 11), so the zone integration target
//! `tests/install` (record.rs, uninstall.rs) proves it on a temporary home folder.

use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

#[cfg(windows)]
use crate::is_reparse_point::is_reparse_point;
use crate::metadata_refusal::metadata_refusal;
#[cfg(windows)]
use host::OPEN_REPARSE_POINT;

pub(crate) fn read_record_text(record: &Path) -> io::Result<Option<String>> {
    let looked = match fs::symlink_metadata(record) {
        Ok(looked) => looked,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if let Some(what) = metadata_refusal(&looked, false) {
        return Err(refusal(record, what));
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

fn read_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, OPEN_REPARSE_POINT);
    options
}

/// Whether the opened handle is the file looked at: the same device and inode.
#[cfg(unix)]
fn opened_as_looked(looked: &fs::Metadata, opened: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    looked.dev() == opened.dev() && looked.ino() == opened.ino()
}

/// Whether the opened handle is a regular file and no reparse point of any kind (a link, a junction, a cloud
/// placeholder). Stable std gives no file identity on Windows, so another regular file swapped in passes.
#[cfg(windows)]
fn opened_as_looked(_looked: &fs::Metadata, opened: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    opened.is_file() && !is_reparse_point(opened.file_attributes())
}
