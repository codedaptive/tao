//! `open_in_folder` on Windows: opens a rule YAML by opening each folder from the drive root down, following no
//! symbolic link or junction on the way and holding every handle each folder's open returns (the handle on the folder
//! itself and, for a OneDrive, compressed or deduplicated folder, its followed handle too) so no folder can be renamed.
//! Every open goes through `open_entry_itself`, so this file has no `unsafe`.

use crate::open_entry_itself::open_entry_itself;
use crate::opened::Opened;
use crate::outside::outside;
use crate::parts_below::parts_below;
use std::fs::File;
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;

/// The Windows form of `open_in_folder`; open_in_folder.rs says the contract. The drive root of `folder` (its prefix,
/// `\\?\C:` among them, and root) is opened, then each component of `folder` and then of `path` below it, each by its
/// full path from that root, with every handle on every folder before it still held open without delete sharing. So
/// no folder on the walk can be renamed or swapped once it is held, and each open meets the entries the earlier opens
/// checked. The rule YAML's own handle on itself is held too, until this returns the handle to read. A failed open or
/// metadata read on the walk down to `folder` names that folder; one below `folder` is `cannot read`. A link, or
/// something that is not a folder where the walk needs one, is refused as changed at any depth.
pub(crate) fn open_in_folder(folder: &Path, path: &Path, check: &str) -> Result<File, String> {
    let parts = parts_below(folder, path, check)?;
    let mut names = folder.components();
    let mut dir: PathBuf = match (names.next(), names.next()) {
        (Some(prefix @ Component::Prefix(_)), Some(root @ Component::RootDir)) => [prefix, root].iter().collect(),
        _ => return Err(outside(check)),
    };
    // Every handle from the root down, kept until the file is open.
    let mut held = Vec::new();
    walked_folder(&dir, &mut held, check, &|err| folder_failed(err, &dir, check))?;
    for part in names {
        let Component::Normal(name) = part else {
            return Err(outside(check));
        };
        dir.push(name);
        walked_folder(&dir, &mut held, check, &|err| folder_failed(err, &dir, check))?;
    }
    let Some((last, dirs)) = parts.split_last() else {
        return Err(format!("ast-grep rule {check} is not a regular file"));
    };
    for name in dirs {
        dir.push(name);
        walked_folder(&dir, &mut held, check, &|err| cannot_read(err, check))?;
    }
    dir.push(last);
    last_entry(&dir, &mut held, check)
}

/// The rule YAML at `path`, the walk's last entry, opened by `open_entry_itself`. A symbolic link or a junction is
/// refused as changed. Another reparse point (a OneDrive, compressed or deduplicated file) is read through the second,
/// followed handle, and its handle on itself goes onto `held`, so the entry stays held until `open_in_folder`
/// returns. A handle read that is not a regular file is refused as not a regular file; any failed open or metadata
/// read is `cannot read`.
fn last_entry(path: &Path, held: &mut Vec<File>, check: &str) -> Result<File, String> {
    let Opened::Entry { read, held: itself } = open_entry_itself(path).map_err(|err| cannot_read(&err, check))? else {
        return Err(changed(check));
    };
    held.extend(itself);
    if !read.metadata().map_err(|err| cannot_read(&err, check))?.is_file() {
        return Err(format!("ast-grep rule {check} is not a regular file"));
    }
    Ok(read)
}

/// Opens the folder at `path` and keeps every handle `open_entry_itself` returns on `held`: the handle on the folder
/// itself and, for a folder that is another kind of reparse point, also its second, followed handle. A symbolic link
/// or a junction, or something that is not a folder where the walk needs one, means the tree changed under the walk.
/// A failed open or metadata read is mapped by `fail`, so one rule holds at every depth. The opens below it are by
/// full path, which Windows resolves through it.
fn walked_folder(
    path: &Path,
    held: &mut Vec<File>,
    check: &str,
    fail: &dyn Fn(&std::io::Error) -> String,
) -> Result<(), String> {
    let Opened::Entry { read, held: itself } = open_entry_itself(path).map_err(|err| fail(&err))? else {
        return Err(changed(check));
    };
    held.extend(itself);
    if read.metadata().map_err(|err| fail(&err))?.file_attributes() & FILE_ATTRIBUTE_DIRECTORY == 0 {
        return Err(changed(check));
    }
    held.push(read);
    Ok(())
}

fn changed(check: &str) -> String {
    format!("ast-grep rule {check} changed while it was opened")
}

fn cannot_read(err: &std::io::Error, check: &str) -> String {
    format!("cannot read ast-grep rule {check}: {err}")
}

/// A failed open or metadata read of the folder `dir` on the walk down to `folder` names that folder.
fn folder_failed(err: &std::io::Error, dir: &Path, check: &str) -> String {
    format!("cannot read ast-grep rule {check}: cannot open folder {}: {err}", dir.display())
}
