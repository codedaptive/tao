// codechi:test zit
use super::home::Home;
use crate::app::rule_file_on_disk::rule_file_on_disk;
use std::fs;

#[test]
fn rule_file_on_disk_rows() {
    let home = Home::new();
    let path = home.0.join("tao.toml");
    fs::write(&path, "version = 1\n[[rule]]\nid = \"disk-rule\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n").unwrap();
    let file = rule_file_on_disk(&path).unwrap_or_else(|problems| panic!("reads: {problems:?}"));
    assert_eq!(file.folder, home.0, "reads");
    assert_eq!(file.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), vec!["disk-rule"], "reads");
}
