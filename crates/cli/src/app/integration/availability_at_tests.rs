// codechi:test zit
use super::super::real_ports::real_ports;
use super::super::availability_at::availability_at;
use engines::Availability;
use rules::Engine;
use std::path::Path;

#[test]
fn availability_at_answers_without_a_path_lookup() {
    let missing = std::env::temp_dir().join(format!("cctao-availability-at-missing-{}", std::process::id()));
    assert_eq!(
        availability_at(Engine::Tessera, Path::new(env!("CARGO_MANIFEST_DIR")), real_ports()),
        Availability::NotAvailable { why: engines::entry_of(Engine::Tessera).never.expect("Ting is never available").to_string() },
        "Tessera on an existing folder"
    );
    // The io error's text is the OS's own (it differs between unix and Windows), so it is taken from the same call
    // on the same missing folder.
    let io_error = std::fs::canonicalize(&missing).unwrap_err();
    assert_eq!(
        availability_at(Engine::Eslint, &missing, real_ports()),
        Availability::NotAvailable {
            why: format!("cannot resolve the rule file's folder {}: {io_error}", missing.display())
        },
        "a missing folder gives NotAvailable naming the folder and the io error"
    );
}
