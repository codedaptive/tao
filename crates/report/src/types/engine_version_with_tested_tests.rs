// codechi:test rit
//! Unit tests for engine_version_with_tested.rs: `tested` is set as given; the engine and the version are kept.

use super::EngineVersion;
use rules::Engine;

#[test]
fn tested_is_set_as_given_and_the_rest_is_kept() {
    for tested in [true, false] {
        let built = EngineVersion::new(Engine::Ruff, Some("0.7.0".to_string())).with_tested(tested);
        assert_eq!(built.tested, tested, "tested {tested}");
        assert_eq!(built.engine, Engine::Ruff, "tested {tested}");
        assert_eq!(built.version.as_deref(), Some("0.7.0"), "tested {tested}");
    }
}
