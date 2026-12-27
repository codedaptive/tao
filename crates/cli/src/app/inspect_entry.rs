use crate::look_why::LookWhy;
use crate::metadata_refusal::metadata_refusal;
use crate::output::Seen;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn inspect_entry(path: &Path, want_folder: bool) -> Result<Seen<Metadata>, LookWhy> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Seen::Missing),
        Err(e) => Ok(Seen::NotRead(e.to_string())),
        Ok(looked) => match metadata_refusal(&looked, want_folder) {
            Some(why) => Err(why),
            None => Ok(Seen::Read(looked)),
        },
    }
}
