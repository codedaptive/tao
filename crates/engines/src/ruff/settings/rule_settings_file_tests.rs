// codechi:test zut
use super::rule_settings_file;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn rule_settings_file_rows() {
    let rows = [
        ("project", "/repo/sub", None, Some("/repo/ruff.toml"), Some(PathBuf::from("/repo/ruff.toml"))),
        ("own config", "/repo/sub", Some("cfg/one.toml"), Some("/repo/ruff.toml"), Some(PathBuf::from("/repo/sub/cfg/one.toml"))),
        ("parent config", "/repo/sub", Some("../x/ruff.toml"), None, Some(PathBuf::from("/repo/x/ruff.toml"))),
        ("relative folder", "sub", Some("own.toml"), None, Some(Path::new("sub").join("own.toml"))),
        ("isolated", "/repo/sub", None, None, None),
    ];
    let mut failed = Vec::new();
    for (name, folder, config, found, expected) in rows {
        let case = std::panic::catch_unwind(|| {
            let extra = config.map(|path| format!("config = '{path}'\n")).unwrap_or_default();
            let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n{extra}");
            let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
            assert_eq!(rule_settings_file(&rule, Path::new(folder), found.map(Path::new)), expected, "{name}");
        });
        if case.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
