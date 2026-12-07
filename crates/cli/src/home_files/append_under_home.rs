//! `append_under_home`: adds one line to a file in a folder under the home folder, as every file cctao writes there is
//! written.
//! Tested through append_savings_log in integration/append_savings_log_tests.rs, its same-file check in
//! integration/same_file_tests.rs, and through the telemetry file in tests/world/telemetry_real.rs.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use super::same_file;
use crate::metadata_refusal::metadata_refusal;
#[cfg(windows)]
use crate::file_flag_open_reparse_point::FILE_FLAG_OPEN_REPARSE_POINT;
#[cfg(windows)]
use crate::is_reparse_point::is_reparse_point;
#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

/// Appends `line` and a newline, as one `write_all`, to `<home>/<folders...>/<file_name>`, making missing folders. When
/// any of `folders` (each taken under the one before it, the first under the home folder) or `file_name` is, when it is
/// looked at, a reparse point of any kind (on Windows), a symbolic link (dangling included), or not a folder or a
/// regular file as expected (`metadata_refusal`), nothing is written. A link swapped in at the file after its look is
/// also refused (on unix at the open; on Windows by the handle check, which refuses every reparse point again; see
/// `open_file`); a file swapped for another regular file after its look is caught on unix and not on Windows. A folder
/// swapped for a link after its look and before the file is opened is not caught. The home folder itself is not looked
/// at. Does nothing when there is no home folder or it is empty; any failure is silent.
pub(crate) fn append_under_home(home: Option<&Path>, folders: &[&str], file_name: &str, line: &str) {
    let Some(home) = home.filter(|home| !home.as_os_str().is_empty()) else {
        return;
    };
    // These files are a convenience: a check never fails or prints because one could not be written.
    let _ = append(home, folders, file_name, line);
}

fn append(home: &Path, folders: &[&str], file_name: &str, line: &str) -> io::Result<()> {
    let mut folder = home.to_path_buf();
    for name in folders {
        folder.push(name);
        ensure_folder(&folder)?;
    }
    // One write_all of line and newline together, on a file opened in append mode: each write goes at the end, and
    // the line goes in one write unless the OS writes it short, so runs at the same time do not interleave lines in
    // practice.
    open_file(&folder.join(file_name))?.write_all(format!("{line}\n").as_bytes())
}

/// Makes `folder` when nothing is there; refuses what `metadata_refusal` refuses as a folder: on Windows any reparse
/// point (a junction included), a symbolic link, or anything that is not a folder. The look uses `symlink_metadata`,
/// so a link there is not followed. Its callers (`append`, `write_state_switch`) check the folders above it one at a
/// time, from the home folder down; the home folder itself is not looked at.
pub(crate) fn ensure_folder(folder: &Path) -> io::Result<()> {
    match fs::symlink_metadata(folder) {
        Ok(looked) if metadata_refusal(&looked, true).is_none() => Ok(()),
        Ok(_) => Err(refusal(folder)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => fs::create_dir(folder),
        Err(e) => Err(e),
    }
}

/// Opens `file` for appending. When nothing is there it is created exclusively (`create_new`); when what is there
/// passes `metadata_refusal` as a file (a regular file; on Windows no reparse point of any kind) it is opened without
/// create, and anything else is refused at the look. On unix both opens carry `O_NOFOLLOW`, so a symbolic link at
/// `file` fails the open itself, and `O_NONBLOCK`, so a FIFO swapped in cannot block it. On Windows they carry
/// `FILE_FLAG_OPEN_REPARSE_POINT`, so a reparse point at `file` is opened itself, not followed. The handle is kept only
/// when its own metadata is a regular file, on Windows only when it also carries no reparse-point attribute (so a
/// reparse point swapped in after the look is refused too), and, for a file that was there, when `same_file` finds it
/// is the file looked at (on unix only; see `same_file`).
fn open_file(file: &Path) -> io::Result<File> {
    let (opened_file, looked) = match fs::symlink_metadata(file) {
        Ok(looked) if metadata_refusal(&looked, false).is_none() => (append_options().open(file)?, Some(looked)),
        Ok(_) => return Err(refusal(file)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (append_options().create_new(true).open(file)?, None),
        Err(e) => return Err(e),
    };
    let opened = opened_file.metadata()?;
    #[cfg(windows)]
    if is_reparse_point(opened.file_attributes()) {
        return Err(refusal(file));
    }
    if opened.is_file() && looked.map_or(true, |looked| same_file(&looked, &opened)) {
        Ok(opened_file)
    } else {
        Err(refusal(file))
    }
}

/// Append mode; on unix also `O_NOFOLLOW | O_NONBLOCK`, on Windows `FILE_FLAG_OPEN_REPARSE_POINT` (see `open_file`).
fn append_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, FILE_FLAG_OPEN_REPARSE_POINT);
    options
}

/// `<path> is not where cctao writes under HOME`: a link or the wrong kind of entry on the file's path.
fn refusal(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::Other, format!("{} is not where cctao writes under HOME", path.display()))
}
