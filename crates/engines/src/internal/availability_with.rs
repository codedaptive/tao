use crate::availability_from::availability_from;
use crate::entry::{lacks_why, Entry};
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::types::Availability;
use rules::Engine;
use std::path::Path;

pub(crate) fn availability_with(
    engine: Engine,
    folder: &Path,
    host: &Host,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
) -> Availability {
    let available = availability_from(engine, Some(folder), host.on_path);
    if available != Availability::Available {
        return available;
    }
    let entry = entry_of(engine);
    match lacks_why(entry, None, probe(entry, folder, host).as_deref()) {
        Some(why) => Availability::NotAvailable { why },
        None => Availability::Available,
    }
}
