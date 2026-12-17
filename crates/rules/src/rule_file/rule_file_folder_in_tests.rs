// codechi:test zut
use crate::RuleFile;
use std::path::Path;

#[test]
fn folder_in() {
    let absolute = if cfg!(windows) { "C:/kit" } else { "/kit" };
    for (label, folder, expected) in [
        ("relative", "kit", "repo/kit"),
        ("dot", ".", "repo/."),
        ("absolute", absolute, absolute),
    ] {
        let file = RuleFile::new(folder.into());
        assert_eq!(file.folder_in(Path::new("repo")), Path::new(expected), "{label}");
    }
}
