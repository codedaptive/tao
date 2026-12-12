use crate::in_scope::in_scope;
use crate::Skipped;
use rules::{RelPath, Rule};

pub(crate) fn skipped_from(rule: &Rule, skipped: Vec<Skipped>, only: &[RelPath]) -> Vec<Skipped> {
    skipped.into_iter()
        .filter(|item| in_scope(rule, &item.path, only))
        .collect()
}
