// codechi:test zut
use crate::unreadable_warning;
use rules::Engine;

#[test]
fn unreadable_warning_rows() {
    for (engine, want) in [
        (Engine::Ruff, Some("cctao: warning: cannot read ruff's version; its findings may differ")),
        (Engine::Tessera, None),
    ] {
        assert_eq!(unreadable_warning(engine).as_deref(), want, "{engine:?}");
    }
}
