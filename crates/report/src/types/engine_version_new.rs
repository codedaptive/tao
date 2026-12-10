//! `EngineVersion::new`: an engine and the version text it reported, if any.

use super::EngineVersion;
use rules::Engine;

impl EngineVersion {
    /// An entry with both fields stored as given; `version` is None when the engine's version could not be read.
    pub fn new(engine: Engine, version: Option<String>) -> Self {
        EngineVersion { engine, version }
    }
}
