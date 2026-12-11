//! `settings_not_read`: the ruff settings files under the rule file's folder that no ruff run reads. It runs git and
//! reads the disk, so its test is ruff/integration/settings_not_read_tests.rs.

use super::ruff_merge_of;
use crate::ruff::ruff_table;
use crate::listed_in_folder::listed_in_folder;
use crate::rule_folder::rule_folder;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

/// The ruff settings files in a subfolder of `file`'s folder in `repo` that no ruff rule's run reads, sorted: every run
/// passes its one settings file by `--config`, and with `--config` ruff reads that file and the files it extends only,
/// never a deeper one (SPEC-engine-settings section 1 How, The settings file passed). The files are the entries git
/// lists for the folder (`listed_in_folder`: tracked, and untracked ones git does not ignore) whose path holds a `/`,
/// that are a regular file or a link to one reached through no linked folder, and that are named `.ruff.toml` or
/// `ruff.toml`, or `pyproject.toml` with ruff settings (`ruff_table`) or that cannot be read; a folder or a dangling
/// link at such a name is absent. A file in the chain of a settings file a ruff rule uses (`ruff_merge_of`'s settings;
/// the file alone when they did not read) is left out, compared canonical. `Err` when the folder does not resolve
/// (`cannot resolve the rule file's folder <path>: <err>`) or git cannot list it (`git cannot list the files of
/// <folder>`).
pub fn settings_not_read(file: &RuleFile, repo: &Path) -> Result<Vec<RelPath>, String> {
    let folder = rule_folder(file, repo)
        .map_err(|err| format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()))?;
    let (_, listed) =
        listed_in_folder(&folder).ok_or_else(|| format!("git cannot list the files of {}", folder.display()))?;
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let merge = ruff_merge_of(file, Some(&folder), &top);
    let read: Vec<PathBuf> = merge
        .settings
        .iter()
        .flat_map(|(path, settings)| settings.as_ref().map_or_else(|_| vec![path.clone()], |settings| settings.chain.clone()))
        .filter_map(|path| path.canonicalize().ok())
        .collect();
    let mut unread: Vec<RelPath> = listed
        .into_iter()
        .filter(|path| {
            let Some((_, name)) = path.as_str().rsplit_once('/') else { return false };
            let on_disk = folder.join(path.as_str());
            if !is_file_reached(&on_disk) {
                return false;
            }
            let settings = match name {
                ".ruff.toml" | "ruff.toml" => true,
                "pyproject.toml" => match std::fs::read_to_string(&on_disk) {
                    Err(_) => true,
                    Ok(text) => matches!(ruff_table(&text, true), Ok(Some(_))),
                },
                _ => false,
            };
            settings && !on_disk.canonicalize().is_ok_and(|canonical| read.contains(&canonical))
        })
        .collect();
    unread.sort();
    Ok(unread)
}

/// True when `on_disk` is a regular file or a link to one (`metadata` follows the link) and its folder is reached
/// through no link: the folder canonicalizes to itself, as the canonical rule file folder it lies under does.
fn is_file_reached(on_disk: &Path) -> bool {
    std::fs::metadata(on_disk).is_ok_and(|meta| meta.is_file())
        && on_disk.parent().is_some_and(|parent| parent.canonicalize().is_ok_and(|canonical| canonical == parent))
}
