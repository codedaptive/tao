use crate::opened::Opened;
use crate::reopen_followed::reopen_followed;
use std::fs::File;
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

pub(crate) const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
pub(crate) const BACKUP_SEMANTICS: u32 = 0x0200_0000;
pub(crate) const SHARE_READ_WRITE: u32 = 0x1 | 0x2;

pub(crate) fn open_entry_itself(path: &Path) -> io::Result<Opened> {
    let mut options = File::options();
    options.read(true).share_mode(SHARE_READ_WRITE);
    let first = options.custom_flags(OPEN_REPARSE_POINT | BACKUP_SEMANTICS).open(path)?;
    let metadata = first.metadata()?;
    if metadata.file_type().is_symlink() {
        return Ok(Opened::Link);
    }
    if reopen_followed(metadata.file_attributes()) {
        let read = options.custom_flags(BACKUP_SEMANTICS).open(path)?;
        return Ok(Opened::Entry { read, held: Some(first) });
    }
    Ok(Opened::Entry { read: first, held: None })
}
