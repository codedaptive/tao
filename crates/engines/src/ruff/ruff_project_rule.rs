//! `ruff_project_rule`: the rule the project's own ruff selectors report under, when the project has any.

use super::{project_settings_of, ruff_settings_file, RUFF_PROJECT};
use crate::rule_folder::rule_folder;
use rules::{Engine, Rule, RuleFile, Severity};
use std::path::Path;

/// The rule `ruff-project` for `file` in `repo`, when the project's ruff settings select codes: its check is those
/// selectors, comma-joined, so the codes the project chose are reported under one rule of their own. The settings are
/// the file ruff uses for the rule file's folder, looked for no higher than the repository's top, and the files it
/// extends, read from the disk; a rule's own `config` file is not the project's and adds nothing. None when the
/// folder does not resolve, no settings file is found, it does not read, or it selects nothing. The fix holds the
/// literal `<code>`, which `ruff_project_fixed` fills in per finding. cli adds the rule to the rule file it runs.
pub fn ruff_project_rule(file: &RuleFile, repo: &Path) -> Option<Rule> {
    let folder = rule_folder(file, repo).ok()?;
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let found = ruff_settings_file(&folder, &top)?;
    let settings = project_settings_of(&found, &|path: &Path| std::fs::read_to_string(path).ok()).ok()?;
    if settings.selectors.is_empty() {
        return None;
    }
    let mut rule = Rule::new(RUFF_PROJECT, Engine::Ruff, &settings.selectors.join(","));
    rule.severity = Severity::Warning;
    rule.fix = "Follow ruff's advice for <code>, or turn it off in tao.toml.".to_string();
    Some(rule)
}
