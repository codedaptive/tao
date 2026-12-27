use super::ensure_folder;
use std::io;
use std::path::Path;

pub(crate) fn try_append_under_home(
    files: &dyn ports::Files,
    home: &Path,
    folders: &[&str],
    file_name: &str,
    line: &str,
) -> io::Result<()> {
    let mut folder = home.to_path_buf();
    for name in folders {
        folder.push(name);
        ensure_folder(&folder, None)?;
    }
    let file = folder.join(file_name);
    files.append(&file, format!("{line}\n").as_bytes()).map_err(|e| crate::file_error_io::file_error_io(&file, &e))
}
