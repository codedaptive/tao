use super::{config_held, ignore_text, GITLEAKS_IGNORE};
use ports::Files;
use rules::RelPath;
use std::path::Path;

pub(crate) fn settings_held(folder: &Path, only: &[RelPath], files: &dyn Files) -> bool {
    only.iter().any(|entry| {
        let dir = folder.join(entry.as_str());
        config_held(&dir, files) || ignore_text(&dir.join(GITLEAKS_IGNORE), files).map_or(true, |text| text.is_some())
    })
}
