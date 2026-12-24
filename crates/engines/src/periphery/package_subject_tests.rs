// codechi:test zut
use super::package_subject;
use std::path::Path;

macro_rules! cases {
    ($( $name:ident => ($package:expr, $root:expr, $top:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() {
            assert_eq!(package_subject(Path::new($package), Path::new($root), Path::new($top)), $expected);
        })+
    };
}

cases! {
    periphery_tidy_root => ("/repo/App", "/repo/App", "/repo", "the package"),
    periphery_tidy_top => ("/repo", "/repo/App", "/repo", "the local package ."),
    periphery_tidy_root_is_top => ("/repo", "/repo", "/repo", "the package"),
}

#[test]
fn periphery_local_package_paths() {
    for (package, expected) in [
        ("/repo/Packages/Inner", "the local package Packages/Inner"),
        ("/other/Inner", "the local package /other/Inner"),
    ] {
        assert_eq!(package_subject(Path::new(package), Path::new("/repo/App"), Path::new("/repo")), expected, "{package}");
    }
}
