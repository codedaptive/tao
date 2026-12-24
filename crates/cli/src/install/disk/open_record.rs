use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;

#[cfg(windows)]
use host::OPEN_REPARSE_POINT;

pub(crate) fn open_record(path: &Path) -> io::Result<fs::File> {
    read_options().open(path)
}

fn read_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, OPEN_REPARSE_POINT);
    options
}
