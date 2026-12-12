use crate::covers::covers;
use rules::{RelPath, Rule};

pub(crate) fn in_scope(rule: &Rule, path: &RelPath, only: &[RelPath]) -> bool {
    rule.applies(path) && (only.is_empty() || only.iter().any(|entry| covers(entry, path)))
}
