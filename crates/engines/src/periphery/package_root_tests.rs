// codechi:test zut
use super::package_root;
use crate::fake_top::FAKE_TOP;
use ports_fakes::FakeFiles;
use std::path::Path;

fn check_root(manifests: &[&str], folder_manifest: bool, expected: Option<&str>) {
    let base = Path::new(FAKE_TOP);
    let top = base.join("repo");
    let folder = top.join("lib/src");
    let mut files = FakeFiles::new().with_folder(base).with_folder(&top).with_folder(top.join("lib")).with_folder(&folder);
    for manifest in manifests {
        files = files.with_file(base.join(manifest), b"");
    }
    if folder_manifest {
        files = files.with_folder(folder.join("Package.swift"));
    }
    assert_eq!(package_root(&folder, &top, &files), Ok(expected.map(|path| base.join(path))));
}

macro_rules! cases {
    ($( $name:ident => ($files:expr, $folder:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { check_root($files, $folder, $expected); })+
    };
}

cases! {
    nearest => (&["repo/lib/src/Package.swift", "repo/Package.swift"], false, Some("repo/lib/src")),
    at_top => (&["repo/Package.swift"], false, Some("repo")),
    above_top => (&["Package.swift"], false, None),
    skips_folder => (&["repo/Package.swift"], true, Some("repo")),
    absent => (&[], false, None),
}
