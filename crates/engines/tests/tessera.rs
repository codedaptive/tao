// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::path::Path;

use engines::{availability_in, Availability};
use rules::Engine;

#[test]
fn tessera_is_not_available_regardless_of_ts_on_path() {
    assert_eq!(availability_in(Engine::Tessera, Path::new(env!("CARGO_MANIFEST_DIR")), disk_ports::disk_ports()), Availability::NotAvailable {
        why: format!("no adapter for {} in this build", Engine::Tessera.name()),
    });
}
