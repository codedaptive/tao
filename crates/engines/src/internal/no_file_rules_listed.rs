use crate::no_file_listed::no_file_listed;
use crate::no_file_match::{no_file_match, NO_FILE_MATCH_WHY};
use crate::refused::refused;
use crate::types::{NoFileRule, Stop};
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

pub(crate) fn no_file_rules_listed(
    file: &RuleFile,
    folder: Option<&Path>,
    files: Result<Option<&[RelPath]>, &Stop>,
    scripts: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
    ports: crate::EnginePorts<'_>,
) -> Vec<NoFileRule> {
    file.rules
        .iter()
        .filter(|rule| refused(rule, &file.refusal_overrides).is_none())
        .filter_map(|rule| {
            let why = match files {
                _ if rule.scope.excludes_every_path() => NO_FILE_MATCH_WHY.to_string(),
                Err(_) => return None,
                Ok(Some(files)) if no_file_match(rule, files) => NO_FILE_MATCH_WHY.to_string(),
                Ok(_) => no_file_listed(rule, folder, &[], scripts, ports, &file.refusal_overrides)?,
            };
            Some(NoFileRule { rule: rule.id.clone(), engine: rule.engine, why })
        })
        .collect()
}
