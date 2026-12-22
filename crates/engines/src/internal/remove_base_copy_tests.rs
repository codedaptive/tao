// codechi:test zut
use crate::base_copy_guard::BaseCopyGuard;
use crate::fake_top::FAKE_TOP;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn cleanup_stops_at_the_first_failed_link() {
    let root = Path::new(FAKE_TOP);
    let copy = root.join("copy");
    let files = FakeFiles::new().with_file(root.join("marker"), "outside")
        .with_link(copy.join("first"), "../marker").with_link(copy.join("last"), "../marker");
    let mut guard = BaseCopyGuard::new(&files);
    assert!(guard.copy.is_none() && guard.links.is_empty());
    guard.copy = Some(copy.clone());
    guard.links.extend([copy.join("first"), copy.join("missing"), copy.join("last")]);
    drop(guard);
    assert_eq!(files.read_link_info(&copy.join("first")), Err(FileError::NotFound));
    assert_eq!(files.read_text(&copy.join("last")).unwrap(), "outside");
}
