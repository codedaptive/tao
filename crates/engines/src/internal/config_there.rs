use crate::held_text::held_text;
use std::path::Path;

pub(crate) fn config_there(path: &Path, files: &dyn ports::Files) -> bool {
    !matches!(held_text(path, files), Ok(None))
}
