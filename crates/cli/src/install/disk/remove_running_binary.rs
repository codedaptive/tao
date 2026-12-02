//! `remove_running_binary`: removes the placed binary that uninstall itself runs from.
//!
//! No sibling ZUT: it removes from the disk, which a unit test may not (rule 11). The zone integration target
//! `tests/install` (uninstall.rs: `run_uninstall` with the host's exe set to the placed binary) covers it, and the
//! validation case install_temp_home runs uninstall by the placed file (on Windows, the rename into the temporary
//! folder).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Removes the file or symlink at `binary` with a line `removed <binary>` on `out`; nothing there, or anything else
/// there such as a folder, is Ok with no line (`apply_uninstall` skips those at a file entry the same way).
/// On Windows, where a running program's file cannot be deleted but can be renamed, a failed removal renames it into
/// `std::env::temp_dir()` as `cctao-uninstalled-<pid>-<n>.exe` with the line `moved <binary> to <temporary file>:
/// Windows does not delete a running program; delete it once this run ends`; when that rename fails too, the error
/// returned names `binary`. On unix a failed removal is returned as it is. Write errors on `out` are ignored.
pub(crate) fn remove_running_binary(binary: &Path, out: &mut dyn Write) -> io::Result<()> {
    match fs::symlink_metadata(binary) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
        Ok(meta) if !(meta.is_file() || meta.file_type().is_symlink()) => return Ok(()),
        Ok(_) => {}
    }
    match fs::remove_file(binary) {
        Ok(()) => {
            let _ = writeln!(out, "removed {}", binary.display());
            Ok(())
        }
        Err(e) if cfg!(windows) => move_aside(binary, &e, out),
        Err(e) => Err(e),
    }
}

/// Renames `binary` to the first free `cctao-uninstalled-<pid>-<n>.exe` in the temporary folder and says so on `out`.
/// `removal` is why it could not be removed, named in the error when the rename fails too.
fn move_aside(binary: &Path, removal: &io::Error, out: &mut dyn Write) -> io::Result<()> {
    let temp = free_temp_name()?;
    match fs::rename(binary, &temp) {
        Ok(()) => {
            let _ = writeln!(
                out,
                "moved {} to {}: Windows does not delete a running program; delete it once this run ends",
                binary.display(),
                temp.display()
            );
            Ok(())
        }
        Err(e) => Err(io::Error::new(
            e.kind(),
            format!("{}: {removal}; moving it to {} failed: {e}", binary.display(), temp.display()),
        )),
    }
}

/// The first `cctao-uninstalled-<pid>-<n>.exe` in `std::env::temp_dir()` with nothing at it, `n` counting from 0.
/// It is looked for first because `fs::rename` on Windows replaces a file already at its destination.
fn free_temp_name() -> io::Result<PathBuf> {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let mut n: u64 = 0;
    loop {
        let temp = dir.join(format!("cctao-uninstalled-{pid}-{n}.exe"));
        match fs::symlink_metadata(&temp) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(temp),
            Err(e) => return Err(e),
            Ok(_) => n += 1,
        }
    }
}
