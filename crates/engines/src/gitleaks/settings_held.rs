use ports::Files;
use rules::RelPath;
use std::path::Path;

const SETTINGS: [&str; 2] = [".gitleaks.toml", ".gitleaksignore"];

pub(crate) fn settings_held(folder: &Path, only: &[RelPath], files: &dyn Files) -> bool {
    only.iter().any(|entry| {
        let dir = folder.join(entry.as_str());
        SETTINGS.iter().any(|name| files.read_info(&dir.join(name)).is_ok())
    })
}
