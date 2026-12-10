//! `availability_with`: whether an engine can be run here and its version is in or above its tested lines, through a
//! host and a version probe given.

use crate::availability_from::availability_from;
use crate::entry::{tested_why, Entry};
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::types::Availability;
use rules::Engine;
use std::path::Path;

/// `availability_from` for `engine` in `folder`, the rule file's absolute canonical folder, with `host`'s PATH lookup;
/// when that says available, the version `probe` reads is held to the entry's tested lines (`tested_why`): a version
/// above the newest line is `Available`, untested; one in no line and not above it, or none read, is `NotAvailable`
/// with that why. An engine not available is never probed, so an
/// absent engine is never "cannot read"; Tessera keeps its `never` why. Production passes `probed_version`; a test
/// passes `engine_version`.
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
    match tested_why(entry, probe(entry, folder, host).as_deref()) {
        Some(why) => Availability::NotAvailable { why },
        None => Availability::Available,
    }
}
