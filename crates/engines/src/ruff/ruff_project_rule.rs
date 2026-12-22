use crate::EnginePorts;
use super::ruff_project_rule_read;
use rules::{Rule, RuleFile};
use std::path::Path;

pub fn ruff_project_rule(file: &RuleFile, repo: &Path, ports: EnginePorts<'_>) -> Option<Rule> {
    ruff_project_rule_read(file, repo, ports).ok().flatten()
}
