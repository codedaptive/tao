//! `version_in`: the version installed for an engine a rule file's folder can run, unjudged. It uses the real PATH,
//! disk and programs, so it has no unit-test sibling: its body, `version_with`, has the unit test.

use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::version_with::version_with;
use rules::Engine;
use std::cell::Cell;
use std::path::Path;

pub fn version_in(engine: Engine, folder: &Path) -> Option<String> {
    version_with(engine, folder, &check_host(None, &Cell::new(None), &Default::default()), probed_version)
}
