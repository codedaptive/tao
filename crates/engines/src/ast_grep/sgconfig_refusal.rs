use super::{native_code_why, nearest_sgconfig};
use crate::failed::failed;
use crate::types::Stop;
use ports::{FileError, Files};
use std::path::Path;

pub(crate) fn sgconfig_refusal(folder: &Path, files: &dyn Files) -> Result<(), Stop> {
    let Some(path) = nearest_sgconfig(folder, files) else { return Ok(()) };
    let name = program_path::strip_verbatim_disk(&path).display().to_string();
    let text = files.read_single_link(path.parent().unwrap_or(folder), &path)
        .and_then(|bytes| String::from_utf8(bytes).map_err(|_| FileError::NotText))
        .map_err(|err| failed(format!("cannot read {name}: {err}; cctao does not run ast-grep there")))?;
    match native_code_why(&name, &text) {
        Some(why) => Err(failed(why)),
        None => Ok(()),
    }
}
