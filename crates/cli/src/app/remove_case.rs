use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn remove_case(folder: &Path) -> io::Result<()> {
    fs::remove_dir_all(folder)?;
    match folder.parent() {
        Some(parent) if is_holder(parent) => fs::remove_dir(parent),
        _ => Ok(()),
    }
}

fn is_holder(folder: &Path) -> bool {
    folder.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with("cctao-baseline-"))
}
