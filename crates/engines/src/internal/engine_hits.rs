use crate::engine_hits_with::engine_hits_with;
use crate::host::Host;
use crate::shellcheck::shell_files;
use crate::types::{EngineVersion, Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn engine_hits(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    versions: &[EngineVersion],
) -> Result<Vec<Hit>, Stop> {
    engine_hits_with(rule, folder, host, versions, &|dir| shell_files(dir, host.ports))
}
