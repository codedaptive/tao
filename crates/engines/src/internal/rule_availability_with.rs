use crate::availability_from::availability_from;
use crate::entry::{lacks_why, Entry};
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::types::Availability;
use rules::Rule;
use std::path::Path;

pub(crate) fn rule_availability_with(
    rule: &Rule,
    folder: &Path,
    host: &Host,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
) -> Availability {
    let available = availability_from(rule.engine, Some(folder), host.on_path);
    if available != Availability::Available {
        return available;
    }
    let entry = entry_of(rule.engine);
    match lacks_why(entry, Some(rule), probe(entry, folder, host).as_deref()) {
        Some(why) => Availability::NotAvailable { why },
        None => Availability::Available,
    }
}
