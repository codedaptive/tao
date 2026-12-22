use super::ruff_settings_between::ruff_settings_between;
use rules::RuleFile;
use std::path::Path;

pub(crate) fn restore_between_files(
    rules: &str,
    settings: &str,
    read: &dyn Fn(&Path) -> Result<Option<Vec<u8>>, String>,
) -> Vec<String> {
    ruff_settings_between(
        RuleFile::folder_of(Path::new(rules)),
        RuleFile::folder_of(Path::new(settings)),
        read,
    )
    .iter()
    .map(|file| file.to_string_lossy().into_owned())
    .collect()
}
