use super::parse_rule_file_at::parse_rule_file_at;
use rules::{Problem, RuleFile};
use std::path::Path;

pub(crate) fn rule_file_on_disk(path: &Path) -> Result<RuleFile, Vec<Problem>> {
    parse_rule_file_at(&host::Disk, path)
}
