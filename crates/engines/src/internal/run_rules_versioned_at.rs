use crate::EnginePorts;
use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::run_rules_versioned_with::run_rules_versioned_with;
use crate::types::CheckedRules;
use rules::{RelPath, RuleFile};
use std::path::Path;

pub fn run_rules_versioned_at(file: &RuleFile, repo: &Path, only: &[RelPath], base: Option<&str>, ports: EnginePorts<'_>) -> CheckedRules {
    check_host(ports, base, |host| run_rules_versioned_with(file, repo, only, host, probed_version))
}
