// codechi:test zit
use ports::FileError;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[test]
fn nul_in_a_path_part_is_other() {
    for bytes in [b"/a\0b".as_slice(), b"/a\0b/c".as_slice()] {
        let path = Path::new(OsStr::from_bytes(bytes));
        let result = crate::open_in_folder::open_in_folder(Path::new("/"), path);
        assert!(matches!(result, Err(FileError::Other(_))), "{path:?}: {result:?}");
    }
}
