//! `open_in_folder` on Windows: opens a rule YAML by opening each folder from the drive root down, following no
//! symbolic link or junction on the way and holding each folder open so it cannot be renamed. std's `OpenOptionsExt`
//! gives every flag the walk needs, so this file has no `unsafe`.

use super::open_in_folder::{outside, parts_below};
use crate::reopen_followed::reopen_followed;
use std::fs::{File, OpenOptions};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};

/// Opens a reparse point (a symbolic link, a junction, a OneDrive or compressed file) itself rather than through it.
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// Lets the open take a folder as well as a file.
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
/// The flags of every open on the walk: the entry itself, folder or file.
const ENTRY_ITSELF: u32 = FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS;
/// FILE_SHARE_READ | FILE_SHARE_WRITE without FILE_SHARE_DELETE: while a handle is open, no one can open its entry
/// for delete, so the entry cannot be renamed, replaced or removed.
const SHARE_NO_DELETE: u32 = 0x1 | 0x2;
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;

/// The Windows form of `open_in_folder`; open_in_folder.rs says the contract. The drive root of `folder` (its prefix,
/// `\\?\C:` among them, and root) is opened, then each component of `folder` and then of `path` below it, each by its
/// full path from that root, with every folder before it still held open without delete sharing. So no folder on the
/// walk can be renamed or swapped once it is held, and each open meets the entries the earlier opens checked.
pub(crate) fn open_in_folder(folder: &Path, path: &Path, check: &str) -> Result<File, String> {
    let parts = parts_below(folder, path, check)?;
    let mut names = folder.components();
    let mut dir: PathBuf = match (names.next(), names.next()) {
        (Some(prefix @ Component::Prefix(_)), Some(root @ Component::RootDir)) => [prefix, root].iter().collect(),
        _ => return Err(outside(check)),
    };
    // Every folder handle from the root down, kept until the file is open.
    let root = open_entry(&dir, ENTRY_ITSELF).map_err(|err| folder_failed(&err, &dir, check))?;
    let mut held = vec![walked_folder(root, check)?];
    for part in names {
        let Component::Normal(name) = part else {
            return Err(outside(check));
        };
        dir.push(name);
        let handle = open_entry(&dir, ENTRY_ITSELF).map_err(|err| folder_failed(&err, &dir, check))?;
        held.push(walked_folder(handle, check)?);
    }
    let Some((last, dirs)) = parts.split_last() else {
        return Err(format!("ast-grep rule {check} is not a regular file"));
    };
    for name in dirs {
        dir.push(name);
        held.push(walked_folder(open_entry(&dir, ENTRY_ITSELF).map_err(|err| cannot_read(&err, check))?, check)?);
    }
    dir.push(last);
    last_entry(&dir, check)
}

/// The rule YAML at `path`, the walk's last entry, opened itself without delete sharing. A symbolic link or a junction
/// (std's `is_symlink`) is refused as changed. Another reparse point (a OneDrive, compressed or deduplicated file)
/// opened itself is not read through its filter, so `path` is opened again, followed, while the first handle still
/// holds the entry against a rename or a swap between the two opens; that second handle is read. The handle read must
/// be a regular file.
fn last_entry(path: &Path, check: &str) -> Result<File, String> {
    let first = open_entry(path, ENTRY_ITSELF).map_err(|err| cannot_read(&err, check))?;
    let meta = first.metadata().map_err(|err| cannot_read(&err, check))?;
    let is_link = meta.file_type().is_symlink();
    if is_link {
        return Err(changed(check));
    }
    let (file, meta) = if reopen_followed(meta.file_attributes(), is_link) {
        let followed = open_entry(path, FILE_FLAG_BACKUP_SEMANTICS).map_err(|err| cannot_read(&err, check))?;
        let meta = followed.metadata().map_err(|err| cannot_read(&err, check))?;
        (followed, meta)
    } else {
        (first, meta)
    };
    if !meta.is_file() {
        return Err(format!("ast-grep rule {check} is not a regular file"));
    }
    Ok(file)
}

/// The entry at `path`, a folder or a file, opened with `flags`, read-only and held without delete sharing.
fn open_entry(path: &Path, flags: u32) -> std::io::Result<File> {
    OpenOptions::new().read(true).share_mode(SHARE_NO_DELETE).custom_flags(flags).open(path)
}

/// `handle` when it is a folder that is not a link. A symbolic link or a junction (std's `is_symlink`), or something
/// that is not a folder where the walk needs one, means the tree changed under the walk. A folder that is another kind
/// of reparse point is walked through: the opens below it are by full path, which Windows resolves through it.
fn walked_folder(handle: File, check: &str) -> Result<File, String> {
    let meta = handle.metadata().map_err(|err| cannot_read(&err, check))?;
    if meta.file_type().is_symlink() || meta.file_attributes() & FILE_ATTRIBUTE_DIRECTORY == 0 {
        return Err(changed(check));
    }
    Ok(handle)
}

fn changed(check: &str) -> String {
    format!("ast-grep rule {check} changed while it was opened")
}

fn cannot_read(err: &std::io::Error, check: &str) -> String {
    format!("cannot read ast-grep rule {check}: {err}")
}

/// A failed open of the folder `dir` on the walk down to `folder` names that folder.
fn folder_failed(err: &std::io::Error, dir: &Path, check: &str) -> String {
    format!("cannot read ast-grep rule {check}: cannot open folder {}: {err}", dir.display())
}
