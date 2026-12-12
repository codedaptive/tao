//! `run_rules_versioned_with`: every rule of a rule file run through a host, with the version of each engine named.

use crate::engine_versions::engine_versions;
use crate::entry::Entry;
use crate::host::Host;
use crate::rule_folder::rule_folder;
use crate::run_rules_counted_with::run_rules_counted_with;
use crate::types::CheckedRules;
use rules::{RelPath, RuleFile};
use std::path::Path;

pub(crate) fn run_rules_versioned_with(
    file: &RuleFile,
    repo: &Path,
    only: &[RelPath],
    host: &Host,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
) -> CheckedRules {
    let engines = engine_versions(file, rule_folder(file, repo).ok().as_deref(), host, probe);
    CheckedRules { runs: run_rules_counted_with(file, repo, only, host, &engines), engines }
}
