use super::RuffNotRead;
use engines::CheckedRules;
use rules::{RelPath, RuleFile};
use std::path::Path;

pub(crate) fn ruff_not_read_at(
    file: &RuleFile,
    repo: &Path,
    checked: &CheckedRules,
    ports: engines::EnginePorts<'_>,
) -> RuffNotRead {
    let Ok(passed_files) = engines::ruff::ruff_settings_passed(file, repo, checked, ports) else {
        return RuffNotRead::default();
    };
    let joined = repo.join(&file.folder);
    let folder = joined.canonicalize().unwrap_or(joined);
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let shown = |path: &Path| match path.strip_prefix(&top) {
        Ok(rel) => RelPath::from_path(rel).as_str().to_owned(),
        Err(_) => path.display().to_string(),
    };
    let unread = engines::ruff::settings_not_read(file, repo, ports)
        .map(|paths| paths.iter().map(|p| shown(&folder.join(p.as_str()))).collect())
        .unwrap_or_default();
    let completed = engines::ruff::ruff_run_completed(checked);
    RuffNotRead { completed, unread, passed: passed_files.iter().map(|p| shown(p)).collect() }
}
