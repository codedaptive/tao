use super::{project_settings_of, ruff_settings_file, RUFF_PROJECT};
use crate::rule_folder::rule_folder;
use rules::{Engine, Rule, RuleFile, Severity};
use std::path::Path;

pub fn ruff_project_rule(file: &RuleFile, repo: &Path) -> Option<Rule> {
    let folder = rule_folder(file, repo).ok()?;
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let found = ruff_settings_file(&folder, &top)?;
    let settings = project_settings_of(&found, &|path| std::fs::read_to_string(path)).ok()?;
    if settings.selectors.is_empty() {
        return None;
    }
    let mut rule = Rule::new(RUFF_PROJECT, Engine::Ruff, &settings.selectors.join(","));
    rule.severity = Severity::Warning;
    rule.fix = "Follow ruff's advice for <code>, or turn it off in tao.toml.".to_string();
    Some(rule)
}
