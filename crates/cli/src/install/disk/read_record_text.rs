use std::fs;
use std::io::{self, Read};
use std::path::Path;

use crate::metadata_refusal::metadata_refusal;
#[cfg(windows)]
use host::is_reparse_point;

pub(crate) fn read_record_text(
    record: &Path,
    open: impl FnOnce(&Path) -> io::Result<fs::File>,
) -> io::Result<Option<String>> {
    let looked = match fs::symlink_metadata(record) {
        Ok(looked) => looked,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if let Some(what) = metadata_refusal(&looked, false) {
        let why = refusal(record, what);
        return Err(match what {
            crate::look_why::LookWhy::ReparsePoint | crate::look_why::LookWhy::SymbolicLink => io::Error::new(
                io::ErrorKind::Other,
                format!("{why} (override: {})", rules::HomeSetting::InstallRecordThroughLinks.name()),
            ),
            _ => why,
        });
    }
    let mut file = open(record)?;
    if !opened_as_looked(&looked, &file.metadata()?) {
        return Err(refusal(record, "changed while it was being read"));
    }
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok(Some(text))
}

fn refusal(record: &Path, what: impl std::fmt::Display) -> io::Error {
    io::Error::new(
        io::ErrorKind::Other,
        format!("{} {what}, not the install record cctao install writes", record.display()),
    )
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
