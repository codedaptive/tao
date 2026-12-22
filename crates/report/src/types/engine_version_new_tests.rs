// codechi:test rit
//! Unit tests for engine_version_new.rs: the engine and the version land in their fields as given, and `tested` is true.

use super::EngineVersion;
use rules::Engine;

#[test]
fn both_fields_are_stored_as_given_and_tested_is_true() {
    for (case, built, engine, version) in [
        (
            "with a version",
            EngineVersion::new(Engine::AstGrep, Some("0.39.1".to_string())),
            Engine::AstGrep,
            Some("0.39.1"),
        ),
        ("with none", EngineVersion::new(Engine::Ruff, None), Engine::Ruff, None),
    ] {
        assert_eq!(built.engine, engine, "{case}");
        assert_eq!(built.version.as_deref(), version, "{case}");
        assert!(built.tested, "{case}");
    }
}
