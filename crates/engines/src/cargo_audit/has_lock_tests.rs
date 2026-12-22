// codechi:test zut
use super::has_lock;
use crate::fake_top::FAKE_TOP;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn has_lock_cases() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new()
        .with_file(top.join("regular/Cargo.lock"), b"")
        .with_file(top.join("linked/target"), b"")
        .with_link(top.join("linked/Cargo.lock"), "target")
        .with_folder(top.join("folder/Cargo.lock"))
        .with_folder(top.join("absent"));
    for (case, expected) in [("regular", true), ("linked", false), ("folder", false), ("absent", false)] {
        assert_eq!(has_lock(&top.join(case), &files), expected, "{case}");
    }
}
