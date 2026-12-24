use std::io;
use std::path::Path;

use crate::file_error_io::file_error_io;
use crate::RecordEntry;

pub(crate) fn make_dirs(files: &dyn ports::Files, dir: &Path, placed: &mut Vec<RecordEntry>) -> io::Result<()> {
    let missing: Vec<&Path> = dir.ancestors().take_while(|folder| files.read_info(folder).is_err()).collect();
    for folder in missing.into_iter().rev() {
        files.make_dir(folder).map_err(|e| file_error_io(folder, &e))?;
        placed.push(RecordEntry::Dir(folder.to_path_buf()));
    }
    Ok(())
}
