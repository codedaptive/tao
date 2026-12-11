//! `run_rules_versioned_at`: every rule of a rule file run by its engine against a base commit, with the version of
//! each engine named.

use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::run_rules_versioned_with::run_rules_versioned_with;
use crate::types::CheckedRules;
use rules::{RelPath, RuleFile};
use std::cell::Cell;
use std::path::Path;

pub fn run_rules_versioned_at(file: &RuleFile, repo: &Path, only: &[RelPath], base: Option<&str>) -> CheckedRules {
    run_rules_versioned_with(file, repo, only, &check_host(base, &Cell::new(None), &Default::default()), probed_version)
}
