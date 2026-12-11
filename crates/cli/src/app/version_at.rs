//! `version_at`: the version installed for an engine a rule file in a folder can run, asked of the folder's canonical
//! path. It uses the real disk and PATH, and a ZUT uses only pure code (rules/global.md rule 11), so it has no ZUT
//! sibling; its binary-level proof is a cli->engines RIT, Nagatha's to write.

use rules::Engine;
use std::path::Path;

/// The version `engines::version_in` reads for `engine` in `folder`, canonicalized as `availability_at` does; None
/// when the folder cannot be canonicalized, the engine is not available, or its version cannot be read. `version_in`
/// shares `availability_in`'s per-process probe memo, so after `availability_at` the program is not probed again.
pub(crate) fn version_at(engine: Engine, folder: &Path) -> Option<String> {
    std::fs::canonicalize(folder).ok().and_then(|canonical| engines::version_in(engine, &canonical))
}
