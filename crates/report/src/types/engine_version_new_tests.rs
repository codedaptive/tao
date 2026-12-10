//! ZUT for engine_version_new.rs: the engine and the version land in their fields as given.

use super::EngineVersion;
use rules::Engine;

#[test]
fn both_fields_are_stored_as_given() {
    for (case, built, expected) in [
        (
            "with a version",
            EngineVersion::new(Engine::AstGrep, Some("0.39.1".to_string())),
            EngineVersion { engine: Engine::AstGrep, version: Some("0.39.1".to_string()) },
        ),
        (
            "with none",
            EngineVersion::new(Engine::Ruff, None),
            EngineVersion { engine: Engine::Ruff, version: None },
        ),
    ] {
        assert_eq!(built, expected, "{case}");
    }
}
