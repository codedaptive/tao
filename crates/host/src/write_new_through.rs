use crate::must_remove::must_remove;
use std::fs::{self, File};
use std::io;
use std::path::Path;

pub(crate) fn write_new_through(
    path: &Path,
    bytes: &[u8],
    mode: Option<u32>,
    write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    set_mode: impl Fn(&File, u32) -> io::Result<()>,
) -> io::Result<()> {
    #[cfg(unix)]
    let mut file = if mode.is_some() { create_private(path)? } else { File::create_new(path)? };
    #[cfg(not(unix))]
    let mut file = File::create_new(path)?;
    let written = match mode.filter(|_| cfg!(unix)) {
        Some(m) => set_mode(&file, 0o600)
            .and_then(|()| write(&mut file, bytes))
            .and_then(|()| set_mode(&file, m)),
        None => write(&mut file, bytes),
    };
    if must_remove(&written) {
        drop(file);
        let _ = fs::remove_file(path);
    }
    written
}

#[cfg(unix)]
fn create_private(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    File::options().write(true).create_new(true).mode(0o600).open(path)
}
