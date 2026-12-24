// codechi:test zit
use crate::entry::TempDir;
use crate::ruff::{ruff_merge_of, RUFF_PROJECT};
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, Rule, RuleFile, SettingsWin};
use std::path::Path;

#[test]
fn ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed() {
    let mut failed = Vec::new();
    let root = Path::new(if cfg!(windows) { "C:\\" } else { "/" }).join("w");
    let found = root.join("ruff.toml");
    let own = root.join("a.toml");
    let project = Rule::new("ruff-project", Engine::Ruff, "F");
    let tao = Rule::new("r", Engine::Ruff, "E711");
    let configured = Rule { config: Some("a.toml".into()), ..Rule::new("a", Engine::Ruff, "B") };
    let other = Rule { config: Some("other.toml".into()), ..Rule::new("c", Engine::Clippy, "unused") };
    for (name, folder, rules, discovered, paths, checks, copies) in [
        ("no rule folder", None, vec![tao.clone(), configured.clone()], None, vec![], vec!["E711", "B"], vec![]),
        ("shared in first-use order", Some(&root), vec![project.clone(), configured.clone(), tao.clone()],
            Some(&found), vec![&found, &own], vec!["B", "E711"], vec![&found]),
        ("other engine", Some(&root), vec![other], Some(&found), vec![], vec![], vec![]),
        ("project only", Some(&root), vec![project], Some(&found), vec![&found], vec![], vec![]),
        ("copy failure", Some(&root), vec![configured, tao], Some(&found), vec![&own, &found], vec!["B", "E711"], vec![&found]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut files = FakeFiles::new().with_file(&found, "ignore = ['F401']").with_file(&own, "select = ['B']");
            if name == "copy failure" {
                files = files.with_failing_call(FilesOp::MakeTempDir, 1, FileError::Other("copy denied".into()));
            }
            let mut file = RuleFile::parse("version = 1\nsettings_win = 'tao'\n", &root).unwrap();
            file.rules = rules;
            let merge = ruff_merge_of(&file, folder.map(|path| path.as_path()), &root, &files);
            assert_eq!(merge.found.as_ref(), discovered, "{name}");
            assert_eq!(merge.settings.iter().map(|item| &item.0).collect::<Vec<_>>(), paths, "{name}");
            assert_eq!(merge.tao_checks, checks, "{name}");
            assert_eq!(merge.stripped.iter().map(|item| &item.0).collect::<Vec<_>>(), copies, "{name}");
            for (_, copy) in &merge.stripped {
                let error = if name == "copy failure" { Some("copy denied") } else { None };
                assert_eq!(copy.as_ref().err().map(String::as_str), error, "{name}");
            }
        });
        if row.is_err() { failed.push(name); }
    }
    for (name, rule, expected, selectors, checks) in [
        ("own config over discovery", Rule { config: Some("own.toml".into()), ..Rule::new("r", Engine::Ruff, "E711") },
            "own.toml", vec!["B"], vec!["E711"]),
        ("project without Tao rules", Rule::new(RUFF_PROJECT, Engine::Ruff, "F"), "ruff.toml", vec!["F"], vec![]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let root = TempDir::write(&host::Disk, "ruff-merge", "ruff.toml", "select = ['F']").unwrap();
            let folder = std::fs::canonicalize(&root.path).unwrap();
            std::fs::write(folder.join("own.toml"), "select = ['B']").unwrap();
            let mut file = RuleFile::parse("version = 1\nsettings_win = 'project'\n", &folder).unwrap();
            file.rules = vec![rule];
            let merge = ruff_merge_of(&file, Some(&folder), &folder, crate::disk_ports::disk_ports().files);
            assert_eq!(merge.found, Some(folder.join("ruff.toml")), "{name}");
            assert_eq!(merge.settings.len(), 1, "{name}");
            assert_eq!(merge.settings[0].0, folder.join(expected), "{name}");
            assert_eq!(merge.settings[0].1.as_ref().unwrap().selectors, selectors, "{name}");
            assert_eq!(merge.tao_checks, checks, "{name}");
        });
        if row.is_err() { failed.push(name); }
    }
    for (name, preference, text, copies) in [
        ("project with silencer", "project", "[lint]\nselect = ['F']\nignore = ['F401']\n", 0),
        ("tao without silencer", "tao", "[lint]\nselect = ['F']\n", 0),
        ("tao with silencer", "tao", "[lint]\nselect = ['F']\nignore = ['F401']\n", 1),
        ("project without silencer", "project", "[lint]\nselect = ['F']\n", 0),
        ("missing extend", "project", "extend = 'missing.toml'", 0),
    ] {
        let row = std::panic::catch_unwind(|| {
            let root = TempDir::write(&host::Disk, "ruff-merge", "ruff.toml", text).unwrap();
            let folder = std::fs::canonicalize(&root.path).unwrap();
            let file = RuleFile::parse(&format!(
                "version = 1\nsettings_win = '{preference}'\n\
                 [[rule]]\nid = 'r'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n"
            ), Path::new(".")).unwrap();
            let merge = ruff_merge_of(&file, Some(&folder), &folder, crate::disk_ports::disk_ports().files);
            let settings_path = folder.join("ruff.toml");
            let win = if preference == "tao" { SettingsWin::Tao } else { SettingsWin::Project };
            assert_eq!(merge.settings_win, win, "{name}");
            assert_eq!(merge.found, Some(settings_path.clone()), "{name}");
            assert_eq!(merge.tao_checks, vec!["E711"], "{name}");
            assert_eq!(merge.settings.len(), 1, "{name}");
            assert_eq!(merge.settings[0].0, settings_path, "{name}");
            if name == "missing extend" {
                let missing = folder.join("missing.toml");
                let why = format!("cannot read the ruff settings {}: no such file or folder", missing.display());
                assert_eq!(merge.settings[0].1, Err(why), "{name}");
            } else {
                assert_eq!(merge.settings[0].1.as_ref().unwrap().selectors, vec!["F"], "{name}");
            }
            assert_eq!(merge.stripped.len(), copies, "{name}");
            if copies == 1 { assert!(merge.stripped[0].1.as_ref().unwrap().path.is_file(), "{name}"); }
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
