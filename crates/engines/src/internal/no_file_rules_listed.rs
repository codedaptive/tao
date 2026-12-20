use crate::excludes_every_path::excludes_every_path;
use crate::no_file_listed::no_file_listed;
use crate::no_file_match::{no_file_match, NO_FILE_MATCH_WHY};
use crate::refused::refused;
use crate::types::{NoFileRule, Stop};
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

pub(crate) fn no_file_rules_listed(
    file: &RuleFile,
    folder: Option<&Path>,
    files: Option<&[RelPath]>,
    scripts: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
) -> Vec<NoFileRule> {
    file.rules
        .iter()
        .filter(|rule| refused(rule).is_none())
        .filter_map(|rule| {
            let why = if excludes_every_path(rule) || files.is_some_and(|files| no_file_match(rule, files)) {
                NO_FILE_MATCH_WHY.to_string()
            } else if let Some(why) = no_file_listed(rule, folder, scripts) {
                why
            } else {
                return None;
            };
            Some(NoFileRule { rule: rule.id.clone(), engine: rule.engine, why })
        })
        .collect()
}
