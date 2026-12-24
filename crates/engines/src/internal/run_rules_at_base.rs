use crate::EnginePorts;
use crate::base_checked::base_checked;
use crate::types::CheckedRules;
use crate::unknown_rule_run::unknown_rule_run;
use rules::{RelPath, RuleFile};
use std::io::Write;
use std::path::Path;

pub fn run_rules_at_base(
    file: &RuleFile,
    repo: &Path,
    only: &[RelPath],
    base: &str,
    ids: &[String],
    ports: EnginePorts<'_>,
    err: &mut dyn Write,
) -> CheckedRules {
    let (picked, unknown) = file.cut_to_ids(ids);
    let mut checked = base_checked(&picked, repo, only, base, ports, err);
    checked.runs.extend(unknown.iter().map(|id| unknown_rule_run(id)));
    checked
}
