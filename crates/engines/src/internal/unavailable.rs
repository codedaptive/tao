use crate::entry_of::entry_of;
use crate::program_for::program_for;
use crate::types::Stop;
use rules::Engine;
use std::path::Path;

pub(crate) fn unavailable(engine: Engine, folder: Option<&Path>, on_path: impl Fn(&str) -> bool, ports: crate::EnginePorts<'_>) -> Option<Stop> {
    let entry = entry_of(engine);
    if let Some(why) = entry.never {
        return Some(Stop::NotAvailable { why: why.to_string() });
    }
    let local = program_for(entry, folder, ports) != entry.program;
    let found = |name: &&str| (local && *name == entry.program) || on_path(name);
    let missing = entry.needs.iter().find(|name| !found(name))?;
    Some(Stop::NotOnPath { program: missing.to_string() })
}
