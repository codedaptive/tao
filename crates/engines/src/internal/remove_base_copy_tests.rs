// codechi:test zut
use crate::base_copy_guard::BaseCopyGuard;
use crate::fake_top::FAKE_TOP;
use crate::remove_base_copy::remove_base_copy;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn failure_names_the_copy_folder() {
    let copy = PathBuf::from(format!("{FAKE_TOP}/copy"));
    let link = Path::new(FAKE_TOP).join("link");
    for (case, files, expected) in [
        ("missing link", FakeFiles::new().with_folder(&copy), Err(if cfg!(windows) {
            "cctao: cannot remove the base copy C:/work/copy: no such file or folder"
        } else {
            "cctao: cannot remove the base copy /work/copy: no such file or folder"
        })),
        ("refused copy", FakeFiles::new().with_link(&link, "copy").with_unreadable_folder(&copy), Err(if cfg!(windows) {
            "cctao: cannot remove the base copy C:/work/copy: permission denied"
        } else {
            "cctao: cannot remove the base copy /work/copy: permission denied"
        })),
        ("removable", FakeFiles::new().with_link(&link, "copy").with_folder(&copy), Ok(())),
    ] {
        let result = remove_base_copy(&copy, std::slice::from_ref(&link), &files);
        assert_eq!(result, expected.map_err(String::from), "{case}");
        assert_eq!(files.read_link_info(&link), Err(FileError::NotFound), "{case}");
    }
}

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
