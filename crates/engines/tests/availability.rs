// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::path::Path;

use engines::{availability_in, Availability};
use rules::Engine;

#[test]
fn installed_engines_are_available() {
    let engines = [Engine::Clippy, Engine::SwiftLint, Engine::Ruff, Engine::AstGrep];
    for engine in engines.into_iter().filter(|engine| !cfg!(windows) || *engine != Engine::SwiftLint) {
        assert_eq!(availability_in(engine, Path::new(env!("CARGO_MANIFEST_DIR")), disk_ports::disk_ports()), Availability::Available, "{engine:?}");
    }
}
