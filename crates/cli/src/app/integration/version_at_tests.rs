// codechi:test zit
use super::super::real_ports::real_ports;
use super::super::version_at::version_at;
use rules::Engine;
use std::path::PathBuf;

#[test]
fn version_at_rows() {
    let cases = [
        ("Tessera on an existing folder", Engine::Tessera, PathBuf::from(env!("CARGO_MANIFEST_DIR")), None),
        (
            "engine on a missing folder",
            Engine::Eslint,
            std::env::temp_dir().join(format!("cctao-version-at-missing-{}", std::process::id())),
            None,
        ),
    ];
    for (name, engine, folder, expected) in cases {
        assert_eq!(version_at(engine, &folder, real_ports()), expected, "{name}");
    }
}
