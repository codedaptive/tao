//! `EngineVersion::with_tested`: the entry with `tested` set as cli hands it.

use super::EngineVersion;

impl EngineVersion {
    /// The entry with `tested` set as given, `engine` and `version` kept: false when the version is newer than every
    /// line engines tested.
    pub fn with_tested(self, tested: bool) -> Self {
        EngineVersion { tested, ..self }
    }
}
