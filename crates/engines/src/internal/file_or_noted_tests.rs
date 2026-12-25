// codechi:test zut
use crate::file_or_noted::file_or_noted;
use ports::FileError;
use std::cell::RefCell;
use std::path::Path;

#[test]
fn file_or_noted_cases() {
    let first = "/a: cctao cannot read it: permission denied; exceptions go in the rule file";
    let unread = RefCell::new(None);
    for (found, path, want, noted) in [
        (Ok(true), "/file", true, None),
        (Ok(false), "/absent", false, None),
        (Err(FileError::Other("permission denied".into())), "/a", false, Some(first)),
        (Err(FileError::Other("disk gone".into())), "/b", false, Some(first)),
    ] {
        assert_eq!(file_or_noted(found, Path::new(path), &unread), want, "{path}");
        assert_eq!(unread.borrow().as_deref(), noted, "{path}");
    }
}
