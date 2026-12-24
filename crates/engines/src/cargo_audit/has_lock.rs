use super::CARGO_LOCK;
use crate::is_file_not_followed::is_file_not_followed;
use ports::Files;
use std::path::Path;

pub(crate) fn has_lock(folder: &Path, files: &dyn Files) -> bool {
    is_file_not_followed(files, &folder.join(CARGO_LOCK))
}
