// codechi:test zit
use super::home::Home;
use crate::app::rule_file_on_disk::rule_file_on_disk;
use std::fs;

#[test]
fn rule_file_on_disk_rows() {
    for name in ["reads", "missing"] {
        let home = Home::new();
        let path = home.0.join("tao.toml");
        if name == "reads" {
            fs::write(&path, "version = 1\n[[rule]]\nid = \"disk-rule\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Remove import.\"\n").unwrap();
            let file = rule_file_on_disk(&path).unwrap_or_else(|problems| panic!("{name}: {problems:?}"));
            assert_eq!(file.folder, home.0, "{name}");
            assert_eq!(file.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), vec!["disk-rule"], "{name}");
        } else {
            let problems = rule_file_on_disk(&path).unwrap_err();
            assert_eq!(problems.len(), 1, "{name}");
            assert_eq!(problems[0].what, format!("cannot read {}: no such file or folder", path.display()), "{name}");
        }
    }
}
