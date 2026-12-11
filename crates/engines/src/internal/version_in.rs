//! `version_in`: the version installed for an engine a rule file's folder can run, unjudged. It uses the real PATH,
//! disk and programs, so it has no unit-test sibling: its body, `version_with`, has the ZUT.

use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::version_with::version_with;
use rules::Engine;
use std::cell::Cell;
use std::path::Path;

/// The version `probed_version` reads for `engine` in `folder`, its absolute canonical folder, as `availability_in`
/// takes; `None` when the engine is not available, has no probe, or the probe read nothing. The version is not held to
/// the entry's tested lines (`newer_warning` and `availability_in` judge it). It passes `probed_version`, as
/// `availability_in` does, so after `availability_in` the same engine and program is not probed again: they share
/// `probed_version`'s per-process memo.
pub fn version_in(engine: Engine, folder: &Path) -> Option<String> {
    version_with(engine, folder, &check_host(None, &Cell::new(None), &Default::default()), probed_version)
}
