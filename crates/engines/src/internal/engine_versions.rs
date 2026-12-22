use crate::availability_from::availability_from;
use crate::entry::Entry;
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::types::{Availability, EngineVersion};
use rules::{Engine, RuleFile};
use std::path::Path;

pub(crate) fn engine_versions(
    file: &RuleFile,
    folder: Option<&Path>,
    host: &Host,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
) -> Vec<EngineVersion> {
    let mut engines: Vec<Engine> = Vec::new();
    for rule in &file.rules {
        if !engines.contains(&rule.engine) {
            engines.push(rule.engine);
        }
    }
    engines
        .into_iter()
        .map(|engine| EngineVersion { engine, version: version(engine, folder, host, probe) })
        .collect()
}

fn version(
    engine: Engine,
    folder: Option<&Path>,
    host: &Host,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
) -> Option<String> {
    if availability_from(engine, folder, host.on_path, host.ports) != Availability::Available {
        return None;
    }
    probe(entry_of(engine), folder?, host)
}
