use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn is_placed(placed: io::Result<PathBuf>, exe: &Path) -> bool {
    let Ok(placed) = placed else {
        return false;
    };
    if cfg!(windows) {
        placed.as_os_str().eq_ignore_ascii_case(exe)
    } else {
        placed == exe
    }
}
