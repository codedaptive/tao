// codechi:test zut
use crate::{Problem, RuleFile, SettingsWin};
use std::path::Path;

#[test]
fn settings_win_value_is_read_and_checked() {
    // `settings_win = ` is 15 characters, so its value starts at column 16 on line 2.
    let problem = |what: &str, fix: &str| Problem { line: 2, col: 16, what: what.into(), fix: fix.into() };
    let rows = [
        ("absent", "", Ok(SettingsWin::Project)),
        ("project", "settings_win = \"project\"\n", Ok(SettingsWin::Project)),
        ("tao", "settings_win = \"tao\"\n", Ok(SettingsWin::Tao)),
        ("unknown", "settings_win = \"both\"\n", Err(vec![problem(
            "unknown settings_win \"both\"", "Use \"project\" or \"tao\"."
        )])),
        ("integer", "settings_win = 7\n", Err(vec![problem(
            "`settings_win` must be a string, not integer", "Write `settings_win` as a string."
        )])),
    ];
    for (name, line, expected) in rows {
        let text = format!("version = 1\n{line}");
        let actual = RuleFile::parse(&text, Path::new(".")).map(|file| file.settings_win);
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn malformed_settings_keep_project_priority() {
    for (name, text) in [("unknown", "settings_win = 'both'"), ("integer", "settings_win = 7")] {
        let doc = toml::de::DeTable::parse(text).unwrap();
        let mut out = Vec::new();
        let priority = super::settings_win_value::settings_win_value(text, doc.get_ref(), &mut out);
        assert_eq!(priority, SettingsWin::Project, "{name}");
        assert_eq!(out.len(), 1, "{name}");
    }
}
