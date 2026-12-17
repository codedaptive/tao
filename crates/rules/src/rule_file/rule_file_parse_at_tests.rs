// codechi:test zut
use crate::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn parse_at() {
    for (label, path, text, expected) in [
        ("nested", "a/b/tao.toml", "version = 1", Ok(PathBuf::from("a/b"))),
        ("bare", "tao.toml", "version = 1", Ok(PathBuf::from("."))),
        ("syntax", "tao.toml", "version = 1\nowner = ?", Err(vec![2])),
    ] {
        let actual = RuleFile::parse_at(Path::new(path), text)
            .map(|file| file.folder)
            .map_err(|errors| errors.iter().map(|e| e.line).collect::<Vec<_>>());
        assert_eq!(actual, expected, "{label}");
    }
}
