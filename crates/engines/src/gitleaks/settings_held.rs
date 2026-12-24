use super::{config_held, GITLEAKS_IGNORE};
use crate::is_file_at::is_file_at;
use ports::Files;
use rules::RelPath;
use std::path::Path;

pub(crate) fn settings_held(folder: &Path, only: &[RelPath], files: &dyn Files) -> bool {
    only.iter().any(|entry| {
        let dir = folder.join(entry.as_str());
        config_held(&dir, files) || is_file_at(files, &dir.join(GITLEAKS_IGNORE))
    })
}
