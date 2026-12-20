// codechi:test zut
use super::open_in_folder;
use std::path::Path;

#[test]
fn invalid_paths_fail_before_opening() {
    let root = Path::new(if cfg!(windows) { "C:/rules" } else { "/rules" });
    for (folder, path) in [
        (root, Path::new("other/r.yml").to_owned()),
        (root, root.join("../r.yml")),
        (Path::new("rules"), "rules/r.yml".into()),
    ] {
        assert_eq!(
            open_in_folder(folder, &path, "r.yml").unwrap_err(),
            "ast-grep rule r.yml is outside the rule file's folder",
            "{path:?}"
        );
    }
}
