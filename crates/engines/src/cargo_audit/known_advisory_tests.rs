// codechi:test zut
use super::known_advisory;
use crate::fake_top::FAKE_TOP;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn known_advisory_cases() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new()
        .with_file(top.join("db/crates/foo/RUSTSEC-2025-0001.md"), b"")
        .with_file(top.join("db/rust/bar/RUSTSEC-2025-0002.md"), b"")
        .with_folder(top.join("db/crates/foo/RUSTSEC-2025-0003.md"))
        .with_folder(top.join("empty"));
    for (db, id, expected) in [
        ("db", "RUSTSEC-2025-0001", true),
        ("db", "RUSTSEC-2025-0002", true),
        ("db", "RUSTSEC-2025-0003", false),
        ("empty", "RUSTSEC-2025-0001", false),
    ] {
        assert_eq!(known_advisory(&top.join(db), id, &files), expected, "{db}: {id}");
    }
}
