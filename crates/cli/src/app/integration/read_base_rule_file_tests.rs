// codechi:test zit
use super::real_clock::real_clock;
use super::real_ports::real_ports;
use super::read_history_tests::id;
use crate::app::{read_base_rule_file::read_base_rule_file, RulesWorld};
use std::path::Path;

#[test]
fn conditions_bare_base_path() {
    let world = RulesWorld {
        rev_parse: &|folder, rev| {
            assert_eq!((folder, rev), (Path::new("."), "main"));
            Ok(Some(id("a")))
        },
        blob_at: &|folder, _, name| {
            assert_eq!((folder, name), (Path::new("."), "tao.toml"));
            Ok(Some(b"version = 1\n".to_vec()))
        },
        ..RulesWorld::real(real_ports(), real_clock())
    };
    let (_, file) = read_base_rule_file(Path::new("tao.toml"), "main", &world).unwrap();
    assert_eq!(file.folder, Path::new("."));
}
