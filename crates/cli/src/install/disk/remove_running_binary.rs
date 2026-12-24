use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(crate) fn remove_running_binary(binary: &Path, temp_dir: &Path, out: &mut dyn Write) -> io::Result<()> {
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
        Err(e) if cfg!(windows) => move_aside(binary, temp_dir, &e, out),
        Err(e) => Err(e),
    }
}

fn move_aside(binary: &Path, temp_dir: &Path, removal: &io::Error, out: &mut dyn Write) -> io::Result<()> {
    let temp = free_temp_name(temp_dir)?;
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

fn free_temp_name(dir: &Path) -> io::Result<PathBuf> {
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
