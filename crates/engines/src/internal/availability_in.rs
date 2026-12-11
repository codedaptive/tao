//! `availability_in`: whether an engine can be run for a rule file's folder at the version installed, a version that
//! must be in one of the entry's tested lines or above its newest one. It uses
//! the real PATH, disk and programs, so it has no unit-test sibling: its body, `availability_with`, has the ZUT, and
//! the zone integration tests tests/tested_versions.rs and tests/availability.rs call it.

use crate::availability_with::availability_with;
use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::types::Availability;
use rules::Engine;
use std::cell::Cell;
use std::path::Path;

/// Whether `engine` can be run for a rule file in `folder`, its absolute canonical folder, with the same program the
/// run uses (`program_for`): ESLint's is the executable file for `eslint` in `<folder>/node_modules/.bin` when there
/// is one, else PATH's; every other name, `node` included, is looked up on PATH. When it can, its version probe runs
/// (once per engine and program for the process, `probed_version`) and the version is held to the entry's tested lines
/// (`tested_why`: a version above the newest line runs, untested).
pub fn availability_in(engine: Engine, folder: &Path) -> Availability {
    availability_with(engine, folder, &check_host(None, &Cell::new(None), &Default::default()), probed_version)
}
