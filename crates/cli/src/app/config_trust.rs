use std::path::{Path, PathBuf};

pub(crate) fn config_trust(files: &dyn ports::Files, config: &Path, repos: &[PathBuf]) -> Option<String> {
    if repos.is_empty() {
        return None;
    }
    let unresolved = |e| format!("cannot tell whether it lies inside the repository being checked: {e}");
    let config = match files.resolve_file(config) {
        Ok(path) => path,
        Err(e) => return Some(unresolved(e)),
    };
    for repo in repos {
        let repo = match files.resolve_dir(repo) {
            Ok(path) => path,
            Err(e) => return Some(unresolved(e)),
        };
        if config.starts_with(&repo) {
            return Some(format!("it lies inside the repository being checked, {}", repo.display()));
        }
    }
    None
}
