use crate::EnginePorts;
use super::{completed_findings, ruff_settings_file, rule_settings_file};
use crate::rule_folder::rule_folder;
use crate::types::CheckedRules;
use rules::{Engine, RuleFile};
use std::path::{Path, PathBuf};

pub fn ruff_settings_passed(file: &RuleFile, repo: &Path, checked: &CheckedRules, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, String> {
    let folder = rule_folder(file, repo, ports.files)
        .map_err(|err| format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()))?;
    let top = ports.files.resolve_dir(repo).unwrap_or_else(|_| repo.to_path_buf());
    let found = ruff_settings_file(&folder, &top, ports.files);
    let mut passed = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        if completed_findings(checked, &rule.id).is_none() {
            continue;
        }
        let Some(path) = rule_settings_file(rule, &folder, found.as_deref()) else { continue };
        if !passed.contains(&path) {
            passed.push(path);
        }
    }
    Ok(passed)
}
