use super::{config_held, GITLEAKS_IGNORE};
use ports::{FileKind, Files};
use rules::RelPath;
use std::path::Path;

pub(crate) fn settings_held(folder: &Path, only: &[RelPath], files: &dyn Files) -> bool {
    only.iter().any(|entry| {
        let dir = folder.join(entry.as_str());
        config_held(&dir, files)
            || files.read_info(&dir.join(GITLEAKS_IGNORE)).is_ok_and(|info| info.kind == FileKind::File)
    })
}
