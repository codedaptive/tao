use super::RuffNotRead;
use engines::CheckedRules;
use rules::{Engine, RuleFile, RuleOutcome};
use std::path::Path;

pub(crate) fn ruff_not_read_at(file: &RuleFile, repo: &Path, checked: &CheckedRules) -> RuffNotRead {
    let Ok(passed_files) = engines::ruff::ruff_settings_passed(file, repo, checked) else {
        return RuffNotRead::default();
    };
    let joined = repo.join(&file.folder);
    let folder = joined.canonicalize().unwrap_or(joined);
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let shown = |path: &Path| path.strip_prefix(&top).unwrap_or(path).display().to_string();
    let unread = engines::ruff::settings_not_read(file, repo)
        .map(|paths| paths.iter().map(|p| shown(&folder.join(p.as_str()))).collect())
        .unwrap_or_default();
    let completed = checked.runs.iter().any(|run| {
        run.engine == Engine::Ruff && run.no_files.is_none() && matches!(run.outcome, RuleOutcome::Findings(_))
    });
    RuffNotRead { completed, unread, passed: passed_files.iter().map(|p| shown(p)).collect() }
}
