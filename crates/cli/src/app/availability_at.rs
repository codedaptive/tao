//! `availability_at`: whether cctao finds an engine for a rule file in a folder, asked of the folder's canonical path.
//! It uses the real disk and PATH, and a unit test uses only pure code (the unit-test rule: a unit test runs no engine), so its
//! tests are not unit tests: integration/availability_at_tests.rs on the real disk, and, through the binary,
//! tests/world/local_eslint_real.rs and tests/world/newer_engine_real.rs.

use engines::Availability;
use rules::Engine;
use std::path::Path;

/// Whether `engine` can be run for a rule file in `folder`: `folder` is canonicalized and handed to
/// `engines::availability_in` (ESLint from the folder's node_modules/.bin, else PATH); when found, its version is probed
/// (once per process) and must be in a tested line or newer than every one. A folder that
/// cannot be canonicalized gives `NotAvailable`, its why naming the folder and the io error; it never falls back to a
/// PATH-only answer.
pub(crate) fn availability_at(engine: Engine, folder: &Path) -> Availability {
    match std::fs::canonicalize(folder) {
        Ok(canonical) => engines::availability_in(engine, &canonical),
        Err(e) => Availability::NotAvailable {
            why: format!("cannot resolve the rule file's folder {}: {e}", folder.display()),
        },
    }
}
