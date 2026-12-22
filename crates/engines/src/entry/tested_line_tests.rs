// codechi:test rit
//! Unit tests for tested_line.rs: the registry's tested lines match whole version parts.

use super::tested_line;
use rules::Engine;

#[test]
fn tested_line_rows() {
    let cases = [
        ("ruff patch in line", Engine::Ruff, "0.17.4", Some("0.17")),
        ("ruff line above", Engine::Ruff, "0.18.0", None),
        ("ruff longer minor", Engine::Ruff, "0.170.1", None),
        ("clippy line", Engine::Clippy, "0.1.95", Some("0.1.95")),
        ("clippy patch below", Engine::Clippy, "0.1.94", None),
        ("clippy fewer parts", Engine::Clippy, "0.1", None),
    ];
    let mut wrong = Vec::new();
    for (name, engine, version, expected) in cases {
        let got = tested_line(engine, version);
        if got != expected {
            wrong.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
