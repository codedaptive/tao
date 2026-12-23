// codechi:test zit
use super::home::Home;
use crate::{app::look::look, output::Seen};
use std::fs;

#[test]
fn path_kinds() {
    let home = Home::new();
    let file = home.0.join("file");
    fs::write(&file, "abc").unwrap();
    assert!(matches!(look(&home.0.join("absent"), false), Seen::Missing), "absent");
    assert!(matches!(look(&file, false), Seen::Read(m) if m.len() == 3), "file");
    assert!(matches!(look(&home.0, true), Seen::Read(m) if m.is_dir()), "folder");
    for (label, path, folder) in [
        ("wrong file", home.0.clone(), false), ("wrong folder", file.clone(), true),
        ("metadata error", home.0.join("x".repeat(300)), false),
    ] {
        assert!(matches!(look(&path, folder), Seen::NotRead(why) if !why.is_empty()), "{label}");
    }
}
