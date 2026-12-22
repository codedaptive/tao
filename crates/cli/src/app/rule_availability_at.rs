use super::canonical_folder::canonical_folder;
use engines::Availability;
use std::path::Path;

pub(crate) fn rule_availability_at(
    rule: &rules::Rule,
    folder: &Path,
    ports: engines::EnginePorts<'_>,
) -> Availability {
    match canonical_folder(folder) {
        Ok(canonical) => engines::rule_availability_in(rule, &canonical, ports),
        Err(why) => Availability::NotAvailable { why },
    }
}
