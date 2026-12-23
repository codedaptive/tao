// codechi:test zut
use super::rule_yaml_path;
use ports::Files;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn rule_yaml_path_compares_canonical_forms() {
    let files = FakeFiles::new()
        .with_file("w/rules/names.yml", b"")
        .with_link("w/alias", "rules")
        .with_folder("w/x");
    let outside = FakeFiles::new()
        .with_file("w/outside.yml", b"")
        .with_link("w/rules/names.yml", "../outside.yml");
    let names = files.resolve_file(Path::new("/w/rules/names.yml")).unwrap();
    for (tree, folder, check, expected) in [
        (&files, "/w/alias", "names.yml", Ok(names.clone())),
        (&files, "/w/x/../rules", "names.yml", Ok(names.clone())),
        (&files, "/w/rules", "names.yml", Ok(names)),
        (
            &outside, "/w/rules", "names.yml",
            Err("ast-grep rule names.yml is outside the rule file's folder".into()),
        ),
        (
            &files, "/w/rules", "missing.yml",
            Err("cannot read ast-grep rule missing.yml: no such file or folder".into()),
        ),
    ] {
        assert_eq!(rule_yaml_path(tree, Path::new(folder), check), expected, "{folder}/{check}");
    }
}
