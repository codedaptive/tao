// codechi:test zut
use crate::temp_name::temp_name;
use ports::FileError;

#[test]
fn names_stay_in_the_temp_folder() {
    for (stem, n, ext, expected) in [
        ("base", 0, None, Ok("cctao-base-42-0".into())),
        ("dart-probe", 15, Some("txt"), Ok("cctao-dart-probe-42-15.txt".into())),
        ("a/../b", 1, None, Err(FileError::Outside)),
        ("base", 2, Some("x/y"), Err(FileError::Outside)),
    ] {
        assert_eq!(temp_name(stem, 42, n, ext), expected, "{stem} {ext:?}");
    }
}
