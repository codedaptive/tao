use crate::engine_version::engine_version;
use crate::entry::Entry;
use crate::host::Host;
use crate::program_for::program_for;
use std::path::{Path, PathBuf};

pub(crate) fn probed_version(entry: &Entry, folder: &Path, host: &Host) -> Option<String> {
    let key = (entry.engine, resolved(entry, folder, host.ports));
    let probed = || host.ports.memo.probed.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(version) = probed().get(&key) {
        return version.clone();
    }
    let version = engine_version(entry, folder, host);
    probed().entry(key).or_insert(version).clone()
}

fn resolved(entry: &Entry, folder: &Path, ports: crate::EnginePorts<'_>) -> PathBuf {
    let program = PathBuf::from(program_for(entry, Some(folder), ports));
    let found = match program.components().count() {
        1 => ports.processes.which(program.as_os_str(), ports.env).unwrap_or(program),
        _ => program,
    };
    ports.files.resolve_file(&found).unwrap_or(found)
}
