use crate::availability_with::availability_with;
use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::{Availability, EnginePorts};
use rules::{Engine, Rule};
use std::path::Path;

pub(crate) fn availability_of(engine: Engine, rule: Option<&Rule>, folder: &Path, ports: EnginePorts<'_>) -> Availability {
    check_host(ports, None, |host| availability_with(engine, rule, folder, host, probed_version))
}
