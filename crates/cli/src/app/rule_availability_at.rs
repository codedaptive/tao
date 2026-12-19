use super::canonical_folder::canonical_folder;
use engines::Availability;
use std::path::Path;

pub(crate) fn rule_availability_at(rule: &rules::Rule, folder: &Path) -> Availability {
    match canonical_folder(folder) {
        Ok(canonical) => engines::rule_availability_in(rule, &canonical),
        Err(why) => Availability::NotAvailable { why },
    }
}
