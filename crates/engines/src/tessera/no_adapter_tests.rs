// codechi:test rit
//! Tests for no_adapter.rs: the no-adapter why uses the engine's name.

use rules::Engine;

#[test]
fn no_adapter_uses_engine_name() {
    assert_eq!(
        super::no_adapter::NO_ADAPTER,
        format!("no adapter for {} in this build", Engine::Tessera.name())
    );
}
