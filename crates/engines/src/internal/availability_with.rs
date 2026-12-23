use crate::availability_from::availability_from;
use crate::entry::{lacks_why, Entry};
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::types::Availability;
use rules::{Engine, Rule};
use std::path::Path;

pub(crate) fn availability_with(
    engine: Engine,
    rule: Option<&Rule>,
    folder: &Path,
    host: &Host,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
) -> Availability {
    let available = availability_from(engine, Some(folder), host.on_path, host.ports);
    if available != Availability::Available {
        return available;
    }
    let entry = entry_of(engine);
    match lacks_why(entry, rule, probe(entry, folder, host).as_deref()) {
        Some(why) => Availability::NotAvailable { why },
        None if rule.is_some_and(|rule| rule.engine == Engine::Git && rule.check == "line_refs") => {
            availability_with(Engine::Ripgrep, None, folder, host, probe)
        }
        None => Availability::Available,
    }
}
