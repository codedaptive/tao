// codechi:test rit
//! Unit tests for engine_version.rs: the exact JSON text, with a version and with none, tested and untested.

use crate::test_json::to_json;
use crate::EngineVersion;
use rules::Engine;

#[test]
fn an_engine_version_serializes_as_engine_version_then_tested() {
    let rows = [
        (
            EngineVersion::new(Engine::AstGrep, Some("0.39.1".to_string())),
            r#"{"engine":"ast-grep","version":"0.39.1","tested":true}"#,
        ),
        (
            EngineVersion::new(Engine::Ruff, Some("0.7.0".to_string())).with_tested(false),
            r#"{"engine":"ruff","version":"0.7.0","tested":false}"#,
        ),
        (EngineVersion::new(Engine::Ruff, None), r#"{"engine":"ruff","version":null,"tested":true}"#),
        (
            EngineVersion::new(Engine::Clippy, None).with_tested(false),
            r#"{"engine":"clippy","version":null,"tested":false}"#,
        ),
    ];
    for (one, expected) in rows {
        assert_eq!(to_json(&one), expected, "{one:?}");
    }
}
