use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn engine_reads(rule: &Rule, _at: &ReadsAt) -> Vec<PathBuf> {
    match rule.engine {
        _ => Vec::new(),
    }
}
