use crate::EnginePorts;
use crate::check_host::check_host;
use crate::probed_version::probed_version;
use crate::version_with::version_with;
use rules::Engine;
use std::path::Path;

pub fn version_in(engine: Engine, folder: &Path, ports: EnginePorts<'_>) -> Option<String> {
    check_host(ports, None, |host| version_with(engine, folder, host, probed_version))
}
