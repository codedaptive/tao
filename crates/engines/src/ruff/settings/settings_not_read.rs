use crate::EnginePorts;
use super::ruff_merge_of;
use crate::ruff::ruff_table;
use crate::listed_in_folder::listed_in_folder;
use crate::rule_folder::rule_folder;
use crate::types::Stop;
use ports::{FileKind, Files};
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

pub fn settings_not_read(file: &RuleFile, repo: &Path, ports: EnginePorts<'_>) -> Result<Vec<RelPath>, String> {
    let folder = rule_folder(file, repo, ports.files)
        .map_err(|err| format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()))?;
    let listed = match listed_in_folder(&folder, ports) {
        Ok(Some((_, listed))) => listed,
        Err(Stop::Failed { stderr, .. }) => {
            return Err(format!("git cannot list the files of {}: {stderr}", folder.display()));
        }
        _ => return Err(format!("git cannot list the files of {}", folder.display())),
    };
    let top = ports.files.resolve_dir(repo).unwrap_or_else(|_| repo.to_path_buf());
    let merge = ruff_merge_of(file, Some(&folder), &top, ports.files);
    let read: Vec<PathBuf> = merge
        .settings
        .iter()
        .flat_map(|(path, settings)| {
            settings.as_ref().map_or_else(|_| vec![path.clone()], |settings| settings.chain.clone())
        })
        .filter_map(|path| ports.files.resolve_file(&path).ok())
        .collect();
    let mut unread: Vec<RelPath> = listed
        .into_iter()
        .filter(|path| {
            let Some((_, name)) = path.as_str().rsplit_once('/') else { return false };
            let on_disk = folder.join(path.as_str());
            if !is_file_reached(&on_disk, ports.files) {
                return false;
            }
            let settings = match name {
                ".ruff.toml" | "ruff.toml" => true,
                "pyproject.toml" => match ports.files.read_text(&on_disk) {
                    Err(_) => true,
                    Ok(text) => !matches!(ruff_table(&text, true), Ok(None)),
                },
                _ => false,
            };
            settings && !ports.files.resolve_file(&on_disk).is_ok_and(|canonical| read.contains(&canonical))
        })
        .collect();
    unread.sort();
    Ok(unread)
}

fn is_file_reached(on_disk: &Path, files: &dyn Files) -> bool {
    files.read_info(on_disk).is_ok_and(|info| info.kind == FileKind::File)
        && on_disk.parent().is_some_and(|parent| files.resolve_dir(parent).is_ok_and(|canonical| canonical == parent))
}
