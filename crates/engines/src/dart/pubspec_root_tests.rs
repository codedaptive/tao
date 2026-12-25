// codechi:test zut
use super::pubspec_root;
use crate::fake_top::FAKE_TOP;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn pubspec_root_cases() {
    let mut failed = Vec::new();
    for (name, manifests, directory, link, expected) in [
        ("at folder", vec!["repo/lib/pubspec.yaml"], None, None, Some("repo/lib")),
        ("nearest ancestor", vec!["repo/pubspec.yaml"], None, None, Some("repo")),
        ("both manifests", vec!["repo/pubspec.yaml", "repo/lib/pubspec.yaml"], None, None, Some("repo/lib")),
        ("above top", vec!["pubspec.yaml"], None, None, None),
        ("pubspec is a folder", vec![], Some("repo/lib/pubspec.yaml"), None, None),
        ("pubspec is a link", vec!["repo/real.yaml"], None, Some(("repo/lib/pubspec.yaml", "../real.yaml")), Some("repo/lib")),
    ] {
        let result = std::panic::catch_unwind(|| {
            let base = Path::new(FAKE_TOP);
            let mut files = FakeFiles::new().with_folder(base.join("repo/lib"));
            for file in manifests { files = files.with_file(base.join(file), "name: example\n"); }
            if let Some(directory) = directory { files = files.with_folder(base.join(directory)); }
            if let Some((path, target)) = link { files = files.with_link(base.join(path), target); }
            assert_eq!(pubspec_root(&base.join("repo/lib"), &base.join("repo"), &files), Ok(expected.map(|path| base.join(path))));
        });
        eprintln!("{name}: {}", if result.is_ok() { "passed" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
