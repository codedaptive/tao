// codechi:test zut
use super::{older_warning, Entry};
use crate::ruff::RUFF;
use rules::Engine;

#[test]
fn older_warning_rows() {
    let v = env!("CARGO_PKG_VERSION");
    for (engine, version, want) in [
        (Engine::Ruff, "0.17", None),
        (Engine::Ruff, "0.17.4", None),
        (Engine::Ruff, "0.18", None),
        (Engine::Ruff, "0.16", Some(format!("cctao: warning: ruff 0.16 is older than cctao {v} was tested with (0.17); its findings may differ"))),
        (Engine::Ruff, "0", Some(format!("cctao: warning: ruff 0 is older than cctao {v} was tested with (0.17); its findings may differ"))),
        (Engine::Ruff, "0.18.0-dev", Some(format!("cctao: warning: ruff 0.18.0-dev is older than cctao {v} was tested with (0.17); its findings may differ"))),
        (Engine::Clippy, "0.1.95", None),
        (Engine::Clippy, "0.1.95.1", None),
        (Engine::Clippy, "0.1.96", None),
        (Engine::Clippy, "0.1.94", Some(format!("cctao: warning: clippy 0.1.94 is older than cctao {v} was tested with (0.1.95); its findings may differ"))),
        (Engine::Tessera, "0", None),
    ] {
        assert_eq!(older_warning(engine, version), want, "{engine:?} {version}");
    }
    let gap = Entry { lines: &["0.16", "0.18"], ..RUFF };
    assert_eq!(
        older_warning::for_entry(&gap, "0.17"),
        Some(format!("cctao: warning: ruff 0.17 is older than cctao {v} was tested with (0.16, 0.18); its findings may differ"))
    );
}
