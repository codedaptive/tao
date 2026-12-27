use super::applying_configs;
use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn markdownlint_reads(_rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let files: Vec<_> = at.files.iter().map(|file| PathBuf::from(file.as_str())).collect();
    held_reads(
        applying_configs(at.folder, &files, &|path| config_there(path, at.fs))
            .into_iter().map(|config| at.folder.join(config)),
        at.fs,
    )
}
