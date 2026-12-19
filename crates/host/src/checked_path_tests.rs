// codechi:test zut
use crate::checked_path::checked_path;
use ports::FileError;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn only_plain_descendants() {
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let folder = root.join("rules");
    for (name, expected) in [
        ("rules/sub/a", Ok((root.to_owned(), vec![OsStr::new("rules"), OsStr::new("sub"), OsStr::new("a")]))),
        ("rules/sub/../a", Err(FileError::Outside)),
        ("rules2/a", Err(FileError::Outside)),
        ("other", Err(FileError::Outside)),
    ] {
        let path = root.join(name);
        assert_eq!(checked_path(&folder, &path), expected, "{name}");
    }
}

#[test]
fn a_relative_folder_is_outside() {
    for name in ["rules/a", "other/a", "rules"] {
        assert_eq!(checked_path(Path::new("rules"), Path::new(name)), Err(FileError::Outside), "{name}");
    }
}
