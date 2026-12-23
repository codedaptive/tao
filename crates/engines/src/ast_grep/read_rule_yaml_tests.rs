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
