// codechi:test zut
//! Warnings use each engine's tested lines and name only versions above the newest line.

use crate::newer_warning;
use rules::Engine;

#[test]
fn newer_warning_rows() {
    let cctao = env!("CARGO_PKG_VERSION");
    let cases = [
        ("ruff above", Engine::Ruff, "0.18.0", Some(format!("cctao: warning: ruff 0.18.0 is newer than cctao {cctao} was tested with (0.17); its findings may differ"))),
        ("ruff in line", Engine::Ruff, "0.17.4", None),
        ("ruff below", Engine::Ruff, "0.16.9", None),
        ("clippy above", Engine::Clippy, "0.1.96", Some(format!("cctao: warning: clippy 0.1.96 is newer than cctao {cctao} was tested with (0.1.95); its findings may differ"))),
        ("Tessera has no lines", Engine::Tessera, "9.0", None),
    ];
    let mut wrong = Vec::new();
    for (name, engine, version, expected) in cases {
        let got = newer_warning(engine, version);
        if got != expected {
            wrong.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
