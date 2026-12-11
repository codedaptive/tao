//! `ruff_not_read_at`: the ruff settings files a check leaves unread, and those it passes, read from the disk and
//! git. It has no sibling ZUT; the world ZIT tests/world/ruff_settings_proof_real.rs covers it.

use super::git_toplevel::git_toplevel;
use super::RuffNotRead;
use rules::{Engine, RuleFile};
use std::path::{Path, PathBuf};

/// The ruff settings files under `file`'s folder in `repo` that no ruff run reads (`engines::ruff::settings_not_read`),
/// and the settings file each ruff rule's run passes: its `config`, else the file ruff uses for the folder
/// (`engines::ruff::ruff_settings_file`, looked for no higher than `repo`, canonical, as engines looks); each passed
/// file once, in first-use order. Every path is shown relative to the repository's top (git's, canonical; `repo`
/// when git gives none), or in full when it is not under it. When `settings_not_read` fails, nothing is unread:
/// the settings-silenced count fails the check's ruff rules then and says why.
pub(crate) fn ruff_not_read_at(file: &RuleFile, repo: &Path) -> RuffNotRead {
    let joined = repo.join(&file.folder);
    let folder = joined.canonicalize().unwrap_or(joined);
    let search_top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let top = git_toplevel(repo).ok().and_then(|top| top.canonicalize().ok()).unwrap_or_else(|| search_top.clone());
    let shown = |path: &Path| path.strip_prefix(&top).unwrap_or(path).display().to_string();
    let unread = engines::ruff::settings_not_read(file, repo)
        .map(|paths| paths.iter().map(|p| shown(&folder.join(p.as_str()))).collect())
        .unwrap_or_default();
    let mut passed_files: Vec<PathBuf> = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        let used = match &rule.config {
            Some(config) => Some(folder.join(config)),
            None => engines::ruff::ruff_settings_file(&folder, &search_top),
        };
        if let Some(used) = used.filter(|used| !passed_files.contains(used)) {
            passed_files.push(used);
        }
    }
    RuffNotRead { unread, passed: passed_files.iter().map(|p| shown(p)).collect() }
}
