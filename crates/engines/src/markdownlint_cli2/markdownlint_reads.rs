use super::applying_configs;
use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn markdownlint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    if rule.config.is_some() {
        return Vec::new();
    }
    let files: Vec<_> = at.files.iter().map(|file| PathBuf::from(file.as_str())).collect();
    applying_configs(at.folder, &files, &|path| regular_text(path, at.fs).is_some())
        .into_iter()
        .map(|config| at.folder.join(config))
        .collect()
}
