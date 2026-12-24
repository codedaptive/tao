// codechi:test zut
use super::rule_yaml_path;
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn rule_yaml_path_cases() {
    let files = FakeFiles::new()
        .with_file("w/rules/names.yml", b"")
        .with_folder("w/rules/sub")
        .with_link("w/rules/ln", "sub")
        .with_link("w/alias", "rules")
        .with_folder("w/x");
    let outside = FakeFiles::new()
        .with_file("w/outside.yml", b"")
        .with_link("w/rules/names.yml", "../outside.yml");
    let linked_folder = FakeFiles::new()
        .with_file("w/rules/real/names.yml", b"")
        .with_link("w/rules/sub", "real");
    let names = PathBuf::from(if cfg!(windows) { r"C:\w\rules\names.yml" } else { "/w/rules/names.yml" });
    for (tree, folder, check, expected) in [
        (&files, "/w/alias", "names.yml", Ok(names.clone())),
        (&files, "/w/x/../rules", "names.yml", Ok(names.clone())),
        (&files, "/w/rules", "names.yml", Ok(names.clone())),
        (&files, "/w/rules", "sub/../names.yml", Ok(names.clone())),
        (&files, "/w/rules", "ln/../names.yml", Ok(names)),
        (
            &files, "/w/rules", "names.yml/",
            Err("ast-grep rule names.yml/ is not a regular file".into()),
        ),
        (
            &files, "/w/rules", "../outside.yml",
            Err("ast-grep rule ../outside.yml is outside the rule file's folder".into()),
        ),
        (
            &outside, "/w/rules", "names.yml",
            Err("ast-grep rule names.yml meets a link: cctao opens a rule YAML without following links".into()),
        ),
        (
            &linked_folder, "/w/rules", "sub/names.yml",
            Err("ast-grep rule sub/names.yml meets a link: cctao opens a rule YAML without following links".into()),
        ),
        (
            &files, "/w/rules", "missing.yml",
            Err("cannot read ast-grep rule missing.yml: no such file or folder".into()),
        ),
    ] {
        assert_eq!(rule_yaml_path(tree, Path::new(folder), check), expected, "{folder}/{check}");
    }
}
