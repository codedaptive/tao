use crate::engine_version::engine_version;
use crate::entry::Entry;
use crate::host::Host;
use crate::program_for::program_for;
use rules::Engine;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

type Probed = HashMap<(Engine, PathBuf), Option<String>>;

pub(crate) fn probed_version(entry: &Entry, folder: &Path, host: &Host) -> Option<String> {
    static PROBED: OnceLock<Mutex<Probed>> = OnceLock::new();
    let key = (entry.engine, resolved(entry, folder, host.ports));
    let mut probed = PROBED.get_or_init(Mutex::default).lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    probed.entry(key).or_insert_with(|| engine_version(entry, folder, host)).clone()
}

fn resolved(entry: &Entry, folder: &Path, ports: crate::EnginePorts<'_>) -> PathBuf {
    let program = PathBuf::from(program_for(entry, Some(folder), ports));
    let found = match program.components().count() {
        1 => ports.processes.which(program.as_os_str(), ports.env).unwrap_or(program),
        _ => program,
    };
    ports.files.resolve_file(&found).unwrap_or(found)
}
