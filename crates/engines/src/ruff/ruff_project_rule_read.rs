use crate::EnginePorts;
use super::{project_settings_of, ruff_settings_file, RUFF_PROJECT};
use crate::rule_folder_or_why::rule_folder_or_why;
use rules::{Engine, Rule, RuleFile, Severity};
use std::path::Path;

pub fn ruff_project_rule_read(file: &RuleFile, repo: &Path, ports: EnginePorts<'_>) -> Result<Option<Rule>, String> {
    let folder = rule_folder_or_why(file, repo, ports.files)?;
    let top = ports.files.resolve_dir(repo).unwrap_or_else(|_| repo.to_path_buf());
    let Some(found) = ruff_settings_file(&folder, &top, ports.files) else {
        return Ok(None);
    };
    let settings = project_settings_of(&found, &|path| ports.files.read_text(path))?;
    if settings.selectors.is_empty() {
        return Ok(None);
    }
    let mut rule = Rule::new(RUFF_PROJECT, Engine::Ruff, &settings.selectors.join(","));
    rule.severity = Severity::Warning;
    rule.fix = "Follow ruff's advice for <code>, or turn it off in tao.toml.".to_string();
    Ok(Some(rule))
}
