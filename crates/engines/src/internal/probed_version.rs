//! `probed_version`: an engine's version, probed once per engine and program for the process. It runs real programs,
//! so it has no unit-test sibling; the zone integration tests tests/tested_versions.rs and tests/availability.rs run
//! it, through `availability_in`. `version_in` calls it too.

use crate::engine_version::engine_version;
use crate::entry::Entry;
use crate::host::Host;
use crate::program_for::program_for;
use rules::Engine;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// What each engine's probe read, by the engine and the program it ran.
type Probed = HashMap<(Engine, PathBuf), Option<String>>;

/// `engine_version`, remembered for the process by `entry`'s engine and the program it runs: `program_for` in
/// `folder`, looked up on PATH when it is a bare name, then canonicalized (the path as found when that fails). So the
/// head run, the base copy's run (whose `node_modules` links lead to the same file), `availability_in` and `version_in`
/// share one probe, while another program at another path gets its own. The lock is held across the probe, so threads
/// asking for the same engine probe it once; a lock a panicking thread left poisoned is taken as it is.
pub(crate) fn probed_version(entry: &Entry, folder: &Path, host: &Host) -> Option<String> {
    static PROBED: OnceLock<Mutex<Probed>> = OnceLock::new();
    let key = (entry.engine, resolved(entry, folder));
    let mut probed = PROBED.get_or_init(Mutex::default).lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    probed.entry(key).or_insert_with(|| engine_version(entry, folder, host)).clone()
}

/// The program `entry` runs in `folder` as a canonical path: a bare name is looked up on PATH first; a name not found,
/// or a path that cannot be canonicalized, is kept as it is.
fn resolved(entry: &Entry, folder: &Path) -> PathBuf {
    let program = PathBuf::from(program_for(entry, Some(folder)));
    let found = match program.components().count() {
        1 => procio::which(&program).unwrap_or(program),
        _ => program,
    };
    std::fs::canonicalize(&found).unwrap_or(found)
}
