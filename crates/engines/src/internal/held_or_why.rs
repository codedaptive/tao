use crate::held_text::held_text;
use crate::unreadable_why::unreadable_why;
use std::path::Path;

pub(crate) fn held_or_why(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, String> {
    held_text(path, files).map_err(|err| unreadable_why(path, &err))
}
