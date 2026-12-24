// codechi:test zut
use super::rule_settings_file;
use rules::RuleFile;
use std::path::{Path, PathBuf};

#[test]
fn rule_settings_file_rows() {
    let rows = [
        ("project", None, Some("/repo/ruff.toml"), Some("/repo/ruff.toml")),
        ("own config", Some("cfg/one.toml"), Some("/repo/ruff.toml"), Some("/repo/sub/cfg/one.toml")),
        ("parent config", Some("../x/ruff.toml"), None, Some("/repo/x/ruff.toml")),
        ("isolated", None, None, None),
    ];
    let mut failed = Vec::new();
    for (name, config, found, expected) in rows {
        let case = std::panic::catch_unwind(|| {
            let extra = config.map(|path| format!("config = '{path}'\n")).unwrap_or_default();
            let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n{extra}");
            let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
            assert_eq!(rule_settings_file(&rule, Path::new("/repo/sub"), found.map(Path::new)), expected.map(PathBuf::from), "{name}");
        });
        if case.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
