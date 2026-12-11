//! `EngineVersion::new`: an engine and the version text it reported, if any, with `tested` true.

use super::EngineVersion;
use rules::Engine;

impl EngineVersion {
    /// An entry with `engine` and `version` stored as given and `tested` true; `version` is None when the engine's
    /// version could not be read. `with_tested` sets `tested` otherwise.
    pub fn new(engine: Engine, version: Option<String>) -> Self {
        EngineVersion { engine, version, tested: true }
    }
}
