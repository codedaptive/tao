// codechi:test zut
use crate::version_in::version_in;
use rules::Engine;
use std::path::Path;

#[test]
fn an_engine_without_an_adapter_has_no_version() {
    assert_eq!(version_in(Engine::Tessera, Path::new("."), crate::fake_ports::fake_ports()), None);
}
