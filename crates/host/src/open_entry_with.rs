use crate::opened::Opened;
use crate::reopen_followed::reopen_followed;
use std::fs::File;
use std::io;

pub(crate) fn open_entry_with(
    first: File,
    metadata: impl FnOnce(&File) -> io::Result<(bool, u32)>,
    reopen: impl FnOnce() -> io::Result<File>,
) -> io::Result<Opened> {
    let (is_symlink, attributes) = metadata(&first)?;
    if is_symlink {
        return Ok(Opened::Link);
    }
    if reopen_followed(attributes) {
        let read = reopen()?;
        return Ok(Opened::Entry { read, held: Some(first) });
    }
    Ok(Opened::Entry { read: first, held: None })
}
