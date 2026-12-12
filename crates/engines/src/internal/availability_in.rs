
use crate::availability_with::availability_with;
use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::types::Availability;
use rules::Engine;
use std::cell::Cell;
use std::path::Path;

pub fn availability_in(engine: Engine, folder: &Path) -> Availability {
    availability_with(engine, folder, &check_host(None, &Cell::new(None), &Default::default()), probed_version)
}
