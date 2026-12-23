use crate::availability_from::availability_from;
use crate::entry::Entry;
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::types::Availability;
use rules::Engine;
use std::path::Path;

pub(crate) fn version_with(
    engine: Engine,
    folder: &Path,
    host: &Host,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
) -> Option<String> {
    if availability_from(engine, Some(folder), host.on_path, host.ports) != Availability::Available {
        return None;
    }
    probe(entry_of(engine), folder, host)
}
