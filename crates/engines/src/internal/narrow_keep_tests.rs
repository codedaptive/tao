// codechi:test zut
use super::narrow_keep::narrow_keep;
use rules::Engine;
use std::path::Path;

#[test]
fn narrow_keep_cases() {
    let rows: [(Engine, &[&str], &[&str]); 10] = [
        (Engine::SwiftLint, &["a.swift"], &["README.md"]),
        (Engine::Periphery, &["a.swift"], &["README.md"]),
        (Engine::GolangciLint, &["main.go"], &["README.md"]),
        (Engine::Rubocop, &["Gemfile"], &["README.md"]),
        (Engine::Eslint, &["a.ts"], &["README.md"]),
        (Engine::CargoAudit, &["Cargo.lock", "sub/Cargo.lock"], &["Cargo.toml", "README.md"]),
        (Engine::Git, &["README.md"], &[]),
        (Engine::Gitleaks, &["README.md"], &[]),
        (Engine::Tessera, &["README.md"], &[]),
        (Engine::Ruff, &["a.py"], &["README.md"]),
    ];
    for (engine, kept, omitted) in rows {
        let keep = narrow_keep(engine);
        for file in kept {
            assert!(keep(Path::new(file)), "{engine:?} should keep {file}");
        }
        for file in omitted {
            assert!(!keep(Path::new(file)), "{engine:?} should omit {file}");
        }
    }
}
