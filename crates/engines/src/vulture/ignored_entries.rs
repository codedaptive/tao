use std::path::{Path, PathBuf};

pub(crate) fn ignored_entries(entries: &[String], top: &Path, folder: &Path) -> Vec<(PathBuf, bool)> {
    entries
        .iter()
        .filter_map(|entry| {
            let (name, is_folder) = match entry.strip_suffix('/') {
                Some(name) => (name, true),
                None => (entry.as_str(), false),
            };
            let full = top.join(name);
            let kept = !name.is_empty()
                && !name.contains(char::REPLACEMENT_CHARACTER)
                && (is_folder || name.ends_with(".py"))
                && full != folder
                && full.starts_with(folder);
            kept.then_some((full, is_folder))
        })
        .collect()
}
