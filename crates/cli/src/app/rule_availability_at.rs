use super::canonical_folder::canonical_folder;
use super::real_ports::real_ports;
use engines::Availability;
use std::path::Path;

pub(crate) fn rule_availability_at(rule: &rules::Rule, folder: &Path) -> Availability {
    match canonical_folder(folder) {
        Ok(canonical) => engines::rule_availability_in(rule, &canonical, real_ports()),
        Err(why) => Availability::NotAvailable { why },
    }
}
