use std::io;
use std::path::Path;

use super::{refused_folder_why, state_folders};
use crate::look_why::LookWhy;

pub(crate) fn first_refused_folder(
    home: &Path,
    state_dir: &Path,
    look: &mut dyn FnMut(&Path) -> io::Result<Option<LookWhy>>,
) -> io::Result<Option<String>> {
    for folder in state_folders(home, state_dir) {
        match look(folder) {
            Ok(None) => {}
            Ok(Some(what)) => return Ok(Some(refused_folder_why(folder, what))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}
