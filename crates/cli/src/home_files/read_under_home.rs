use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use super::{folder_under_home, open_looked};
use crate::metadata_refusal::metadata_refusal;

pub(crate) fn read_under_home(home: Option<&Path>, folders: &[&str], file_name: &str) -> Option<String> {
    let folder = folder_under_home(home, folders)?;
    let mut text = String::new();
    open_file(&folder.join(file_name)).ok()?.read_to_string(&mut text).ok()?;
    Some(text)
}

fn open_file(file: &Path) -> io::Result<File> {
    let looked = fs::symlink_metadata(file)?;
    if metadata_refusal(&looked, false).is_some() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    open_looked(file, &looked)
}
