//! `version_at`: the version installed for an engine a rule file in a folder can run, asked of the folder's canonical
//! path. It uses the real disk and PATH, and a unit test uses only pure code (the unit-test rule: a unit test runs no engine), so
//! it has no unit test sibling; its binary-level proof is the cli->engines integration test tests/world/newer_engine_real.rs.

use rules::Engine;
use std::path::Path;

/// The version `engines::version_in` reads for `engine` in `folder`, canonicalized as `availability_at` does; None
/// when the folder cannot be canonicalized, the engine is not available, or its version cannot be read. `version_in`
/// shares `availability_in`'s per-process probe memo, so after `availability_at` the program is not probed again.
pub(crate) fn version_at(engine: Engine, folder: &Path) -> Option<String> {
    std::fs::canonicalize(folder).ok().and_then(|canonical| engines::version_in(engine, &canonical))
}
