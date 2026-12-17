// codechi:test zit
use crate::entry::TempDir;
use crate::ruff::ruff_merge_of;
use rules::{RuleFile, SettingsWin};
use std::path::Path;

#[test]
fn ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed() {
    for (name, preference, text, copies) in [
        ("tao with silencer", "tao", "[lint]\nselect = ['F']\nignore = ['F401']\n", 1),
        ("project without silencer", "project", "[lint]\nselect = ['F']\n", 0),
        ("missing extend", "project", "extend = 'missing.toml'", 0),
    ] {
        let root = TempDir::write("ruff-merge", "ruff.toml", text).unwrap();
        let folder = std::fs::canonicalize(&root.path).unwrap();
        let file = RuleFile::parse(&format!(
            "version = 1\nsettings_win = '{preference}'\n\
             [[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n"
        ), Path::new(".")).unwrap();
        let merge = ruff_merge_of(&file, Some(&folder), &folder);
        let settings_path = folder.join("ruff.toml");
        let win = if preference == "tao" { SettingsWin::Tao } else { SettingsWin::Project };
        assert_eq!(merge.settings_win, win, "{name}");
        assert_eq!(merge.found, Some(settings_path.clone()), "{name}");
        assert_eq!(merge.tao_checks, vec!["E711"], "{name}");
        assert_eq!(merge.settings.len(), 1, "{name}");
        assert_eq!(merge.settings[0].0, settings_path, "{name}");
        if name == "missing extend" {
            let missing = folder.join("missing.toml");
            let reason = std::fs::read_to_string(&missing).unwrap_err();
            let why = format!("cannot read the ruff settings {}: {reason}", missing.display());
            assert_eq!(merge.settings[0].1, Err(why), "{name}");
        } else {
            assert_eq!(merge.settings[0].1.as_ref().unwrap().selectors, vec!["F"], "{name}");
        }
        assert_eq!(merge.stripped.len(), copies, "{name}");
        if copies == 1 { assert!(merge.stripped[0].1.as_ref().unwrap().path.is_file(), "{name}"); }
    }
}
