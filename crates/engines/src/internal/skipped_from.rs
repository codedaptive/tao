use crate::covers::covers;
use crate::Skipped;
use rules::{RelPath, Rule};

pub(crate) fn skipped_from(rule: &Rule, skipped: Vec<Skipped>, only: &[RelPath]) -> Vec<Skipped> {
    skipped.into_iter()
        .filter(|item| (only.is_empty() || only.iter().any(|entry| covers(entry, &item.path))) && rule.applies(&item.path))
        .collect()
}
