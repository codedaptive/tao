// codechi:test zut
use super::read_rule_yaml;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn read_rule_yaml_reads_through_the_canonical_folder() {
    let files = FakeFiles::new()
        .with_file("w/rules/names.yml", "id: names\n")
        .with_link("w/alias", "rules")
        .with_folder("w/x");
    for folder in ["/w/rules", "/w/alias", "/w/x/../rules"] {
        assert_eq!(read_rule_yaml(&files, Path::new(folder), "names.yml"), Ok("id: names\n".to_string()), "{folder}");
    }
}

#[test]
fn a_resolved_rule_file_can_fail_at_open() {
    let files = FakeFiles::new().with_file("w/names.yml", "id: names\n")
        .with_failing_call(ports_fakes::FilesOp::ReadSingleLink, 1, ports::FileError::Other("permission denied".into()));
    assert_eq!(read_rule_yaml(&files, Path::new("/w"), "names.yml"),
        Err("cannot read ast-grep rule names.yml: permission denied".into()));
}
